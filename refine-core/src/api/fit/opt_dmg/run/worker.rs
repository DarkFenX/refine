use std::sync::Arc;

use itertools::Itertools;

use super::{
    fitting::{AddedFitting, FittingSearch},
    queue::OptDmgSearch,
    set::{PreparedSet, SetSearch},
    task::{SearchTask, Task},
};
use crate::{
    PValue,
    api::fit::opt_dmg::{
        measure::{OptDmgBase, OptDmgRole},
        plan::OptDmgPlan,
        result::OptDmgResult,
        search::{SearchBasis, SearchCache, SearchCandidate, SearchCandidates, SearchInput, SearchWorker},
        support::{OptDmgFitted, OptDmgSet, Visit},
    },
    sol::SolCore,
    ud::UFitId,
};

// Relative difference which can come from the order of calculations
const DPS_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-9);

/// Does tasks on its own solar system.
pub(in crate::api::fit::opt_dmg) struct Worker<'a, 'p> {
    pub(super) sol: &'a mut SolCore,
    pub(super) fit_uid: UFitId,
    pub(super) search: &'a OptDmgSearch<'p>,
    pub(super) plan: &'p OptDmgPlan,
    // Fixed candidates, and those which give CPU and powergrid
    pub(super) fitted: OptDmgFitted,
    cache: SearchCache,
}
impl<'p> Worker<'_, 'p> {
    /// Does tasks until there is nothing left to do, and leaves the fit as it was.
    pub(in crate::api::fit::opt_dmg) fn run(sol: &mut SolCore, fit_uid: UFitId, search: &OptDmgSearch) {
        let mut worker = Worker {
            sol,
            fit_uid,
            search,
            plan: search.plan,
            fitted: OptDmgFitted::default(),
            cache: SearchCache::default(),
        };
        while let Some((task, _active)) = search.take_task() {
            worker.process(task);
        }
        worker.fit(&[], &[]);
    }
    fn process(&mut self, task: Task) {
        match task {
            Task::Set(set) => self.process_set(set),
            Task::Fitting(fitting_search) => self.find_fitting(fitting_search),
            Task::AddedFitting(set, added) => self.process_added_fitting(set, added),
            Task::Search(search, task) => self.run_search(search, task),
        }
    }
    /// Returns bool which tells if operation succeeded or failed.
    pub(super) fn fit(&mut self, indexes: &[usize], added_indexes: &[usize]) -> bool {
        self.sol.set_opt_dmg_fitted(
            self.fit_uid,
            &self.plan.candidates,
            &mut self.fitted,
            indexes.iter().chain(added_indexes).copied(),
        )
    }
    // Sets
    fn process_set(&mut self, mut set: OptDmgSet) {
        if !self.fit(&set.indexes, &[]) {
            return;
        }
        let base = self
            .sol
            .get_opt_dmg_base(self.fit_uid, &self.plan.stat, self.plan.fitting_rounding);
        if set.related_fitting.is_none() {
            // These candidates have to be fixed too
            let related = self.find_related_fitting(&set, &base);
            set.related_fitting = Some(related.clone());
            if !self.add_sets(&set, &related) {
                return self.search.give_up();
            }
        }
        let slot_count = self.sol.get_opt_dmg_slot_count(self.fit_uid);
        let (candidates, are_measured_with_set) = self.get_candidates(&set, &base);
        let input = SearchInput {
            plan: self.plan,
            slot_count,
            candidates: &candidates,
            base_dps: base.smooth_dps,
            are_measured_with_set,
        };
        let (candidates, basis) = match self.sol.make_opt_dmg_search_basis(self.fit_uid, &input) {
            None if slot_count > 0 && !candidates.list.is_empty() => match self.fix_unsuitable(&set, &input) {
                Some(result) => result,
                None => return self.search.give_up(),
            },
            basis => (candidates, basis),
        };
        let set = Arc::new(PreparedSet {
            price: self.plan.get_price(&set.indexes),
            set,
            dps: base.dps,
            slot_count,
            fitting: base.fitting,
            candidates,
            basis,
        });
        let added = AddedFitting::new_empty(&set);
        match self.sol.has_opt_dmg_enough_fitting(self.fit_uid, &self.plan.validation) {
            true => {
                self.add_result(&set, &added, base.dps);
                self.find_modules(set, added);
            }
            false => self.search.add_tasks([Task::Fitting(FittingSearch::new(set))]),
        }
    }
    fn process_added_fitting(&mut self, set: Arc<PreparedSet>, added: AddedFitting) {
        if !self.fit(&set.set.indexes, &added.indexes) {
            return;
        }
        // If the set can be fitted without that, it is better alone
        if !set.fitting.is_enough() && self.sol.has_opt_dmg_enough_fitting(self.fit_uid, &self.plan.validation) {
            let dps = self.sol.get_opt_dmg_stat(self.fit_uid, &self.plan.stat);
            self.add_result(&set, &added, dps);
        }
        self.find_modules(set, added);
    }
    // Without free modules
    fn add_result(&self, set: &PreparedSet, added: &AddedFitting, dps: PValue) {
        let indexes = set.set.indexes.iter().chain(&added.indexes).copied();
        self.search.add_result(OptDmgResult::new(self.plan, indexes, dps));
    }
    fn find_modules(&mut self, set: Arc<PreparedSet>, added: AddedFitting) {
        if added.slot_count == 0 || set.candidates.list.is_empty() {
            return;
        }
        let search = Arc::new(SetSearch::new(set, added, self.plan.budget, false));
        self.run_search(search, SearchTask::Start);
    }
    // Get candidates which give CPU or powergrid, but also change damage with this set
    fn find_related_fitting(&mut self, set: &OptDmgSet, base: &OptDmgBase) -> Vec<usize> {
        let plan = self.plan;
        let dps = base.smooth_dps;
        plan.iter_indexes(OptDmgRole::Fitting)
            .filter(|&index| {
                (set.indexes.iter()).any(|&other| plan.is_changing(index, other) || plan.is_changing(other, index))
                    && self.fit(&set.indexes, &[index])
                    && {
                        let new_dps = self.sol.get_opt_dmg_smooth_stat(self.fit_uid, &plan.stat);
                        (new_dps - dps).abs() > dps * DPS_TOLERANCE
                    }
            })
            .collect()
    }
    // Add sets with all ways to add candidates to a set. Returns false if there are too many sets
    fn add_sets(&mut self, set: &OptDmgSet, indexes: &[usize]) -> bool {
        let mut tasks = Vec::new();
        let is_done = self.sol.extend_opt_dmg_set(
            self.fit_uid,
            self.plan,
            &mut self.fitted,
            &mut set.indexes.clone(),
            indexes,
            &mut |_, indexes| {
                if !self.search.count_set() {
                    return Visit::Stop;
                }
                tasks.push(Task::Set(OptDmgSet {
                    indexes: indexes.to_vec(),
                    ..set.clone()
                }));
                Visit::Extend
            },
        );
        self.fit(&set.indexes, &[]);
        self.search.add_tasks(tasks);
        is_done
    }
    // Modules the search does not support become a part of the set, all ways to add them are tried.
    // Returns what is left for the set without them, or nothing if there are too many sets
    fn fix_unsuitable(
        &mut self,
        set: &OptDmgSet,
        input: &SearchInput,
    ) -> Option<(Arc<SearchCandidates>, Option<SearchBasis>)> {
        let (candidates, basis) = self.find_suitable(input);
        let unsuitable: Vec<usize> = (input.candidates.list.iter())
            .map(|candidate| candidate.index)
            .filter(|&index| !candidates.has(index))
            .collect();
        let new_set = OptDmgSet {
            candidates: Some(candidates.clone()),
            ..set.clone()
        };
        self.add_sets(&new_set, &unsuitable).then_some((candidates, basis))
    }
    // Get candidates the search supports. Most of sets have the same ones, so what was found for
    // one of them is likely to be right for others
    fn find_suitable(&mut self, input: &SearchInput) -> (Arc<SearchCandidates>, Option<SearchBasis>) {
        let mut make_basis = |candidates: &SearchCandidates| {
            let input = SearchInput { candidates, ..*input };
            self.sol.make_opt_dmg_search_basis(self.fit_uid, &input)
        };
        let is_shared = std::ptr::eq(input.candidates, &*self.plan.free);
        if is_shared {
            for candidates in self.search.get_suitable_candidates() {
                if let Some(basis) = make_basis(&candidates) {
                    return (candidates, Some(basis));
                }
            }
        }
        let candidates = Arc::new(self.sol.find_opt_dmg_suitable(self.fit_uid, input));
        if is_shared {
            self.search.add_suitable_candidates(candidates.clone());
        }
        let input = SearchInput {
            candidates: &candidates,
            ..*input
        };
        let basis = self.sol.make_opt_dmg_search_basis(self.fit_uid, &input);
        (candidates, basis)
    }
    // Get modules to pick from, and whether they were measured with this set. Most of sets do not
    // change what modules do, so there is no need for that
    fn get_candidates(&mut self, set: &OptDmgSet, base: &OptDmgBase) -> (Arc<SearchCandidates>, bool) {
        let plan = self.plan;
        if set.indexes.iter().any(|&index| plan.is_changing_free(index)) {
            // Types of modules which became a part of the set are not left for the search
            let left_types: Option<Vec<usize>> = set.candidates.as_ref().map(|candidates| {
                let indexes = candidates.list.iter().map(|candidate| candidate.index);
                indexes
                    .map(|index| plan.candidates[index].type_index)
                    .unique()
                    .collect()
            });
            let indexes = (0..plan.candidates.len()).filter(|&index| {
                let type_index = plan.candidates[index].type_index;
                plan.types[type_index].role.can_be_free()
                    && left_types
                        .as_ref()
                        .is_none_or(|left_types| left_types.contains(&type_index))
            });
            return (self.measure(Vec::new(), indexes, base), true);
        }
        if let Some(candidates) = &set.candidates {
            return (candidates.clone(), false);
        }
        let mut idle = plan
            .iter_indexes(OptDmgRole::Idle)
            .filter(|&index| {
                let needs_rigs = plan.get_type(index).needs_rigs;
                (set.indexes.iter())
                    .any(|&other| plan.is_changing(index, other) || needs_rigs && plan.candidates[other].item.is_rig)
            })
            .peekable();
        match idle.peek() {
            Some(..) => (self.measure(plan.free.list.clone(), idle, base), false),
            None => (plan.free.clone(), set.indexes.is_empty()),
        }
    }
    // Adds candidates which are of any use to the list
    fn measure(
        &mut self,
        mut list: Vec<SearchCandidate>,
        indexes: impl Iterator<Item = usize>,
        base: &OptDmgBase,
    ) -> Arc<SearchCandidates> {
        let plan = self.plan;
        for index in indexes {
            let candidate_type = plan.get_type(index);
            let Some(item_uid) = self.sol.add_opt_dmg_item(self.fit_uid, &plan.candidates[index].item) else {
                continue;
            };
            if self
                .sol
                .is_opt_dmg_fit_within_count_limits(self.fit_uid, &plan.validation)
            {
                let alone = self.sol.measure_opt_dmg_alone(
                    self.fit_uid,
                    &plan.stat,
                    plan.fitting_rounding,
                    base,
                    &candidate_type.attrs,
                    item_uid,
                );
                if candidate_type.needs_others || alone.raises_damage(base) {
                    list.push(SearchCandidate { index, alone });
                }
            }
            self.sol.remove_opt_dmg_item(item_uid);
        }
        list.sort_by_key(|candidate| candidate.index);
        Arc::new(SearchCandidates::new(list))
    }
    // Searches
    /// Checks if there can be a set better than the best known one. Limits of the search are what
    /// matters, nothing has to be fitted.
    pub(super) fn has_chance(&mut self, search: &Arc<SetSearch>) -> bool {
        self.make_search_worker(search).has_chance()
    }
    fn make_search_worker<'a>(&'a mut self, search: &'a Arc<SetSearch>) -> SearchWorker<'a, 'p> {
        SearchWorker::new(
            self.sol,
            self.fit_uid,
            self.plan,
            self.search,
            search,
            &mut self.fitted,
            &mut self.cache,
        )
    }
    fn run_search(&mut self, search: Arc<SetSearch>, task: SearchTask) {
        if self.fit(&search.set.set.indexes, &search.added.indexes) {
            self.make_search_worker(&search).process(task);
        }
        // The first pass does not take CPU and powergrid into account, and stops when what it found
        // lacks them
        if !search.finish_task() || !search.is_stopped() {
            return;
        }
        let set = &search.set;
        if search.added.indexes.is_empty() && self.plan.iter_indexes(OptDmgRole::Fitting).next().is_some() {
            self.search.add_tasks([Task::Fitting(FittingSearch::new(set.clone()))]);
        }
        let next = SetSearch::new(set.clone(), search.added.clone(), self.plan.budget, true);
        self.search.add_tasks([Task::Search(Arc::new(next), SearchTask::Start)]);
    }
}
