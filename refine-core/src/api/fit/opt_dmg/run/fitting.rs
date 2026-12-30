use std::sync::Arc;

use super::{
    set::{PreparedSet, SetSearch},
    task::Task,
    worker::Worker,
};
use crate::{
    PValue, Value,
    api::fit::opt_dmg::{
        measure::OptDmgRole,
        plan::OptDmgPlan,
        support::{FITTING_TOLERANCE, OptDmgFitting, Visit},
    },
    sol::SolCore,
    ud::UFitId,
};

/// Candidates which only give CPU and powergrid, and what is left after they are added to a set.
#[derive(Clone)]
pub(in crate::api::fit::opt_dmg) struct AddedFitting {
    pub(in crate::api::fit::opt_dmg) indexes: Vec<usize>,
    pub(super) price: PValue,
    pub(super) slot_count: usize,
    pub(super) fitting: OptDmgFitting,
}
impl AddedFitting {
    /// Nothing is added.
    pub(super) fn new_empty(set: &PreparedSet) -> Self {
        Self {
            indexes: Vec::new(),
            price: PValue::ZERO,
            slot_count: set.slot_count,
            fitting: set.fitting,
        }
    }
    // Checks if it is not worse in anything
    fn is_covering(&self, other: &Self) -> bool {
        self.slot_count >= other.slot_count
            && self.price <= other.price
            && self.fitting.cpu >= other.fitting.cpu
            && self.fitting.powergrid >= other.fitting.powergrid
    }
}

/// What free modules can take at most.
struct Needs {
    cpu: Value,
    powergrid: Value,
}
impl Needs {
    fn new(set: &PreparedSet) -> Self {
        let get_highest = |get_use: fn(&OptDmgFitting) -> Value| {
            let candidates = set.candidates.list.iter();
            candidates
                .map(|candidate| get_use(&candidate.alone.taken))
                .fold(Value::ZERO, Value::max)
        };
        Self {
            cpu: get_highest(|taken| taken.cpu),
            powergrid: get_highest(|taken| taken.powergrid),
        }
    }
    // Anything above what all slots can take is of no use
    fn cap(&self, fitting: OptDmgFitting, slot_count: usize) -> OptDmgFitting {
        let slot_count = PValue::from_usize(slot_count);
        OptDmgFitting {
            cpu: fitting.cpu.min(self.cpu * slot_count),
            powergrid: fitting.powergrid.min(self.powergrid * slot_count),
        }
    }
    fn are_covered(&self, fitting: OptDmgFitting, slot_count: usize) -> bool {
        let slot_count = PValue::from_usize(slot_count);
        fitting.cpu >= self.cpu * slot_count && fitting.powergrid >= self.powergrid * slot_count
    }
}

/// Ways to add CPU and powergrid to a set, with one more module than the last time.
///
/// Every module takes a slot, so the fewer of them there are, the better the result can be. That is
/// why they are added one by one: once it is known what can be done with fewer of them, in most
/// cases it makes no sense to add more.
pub(super) struct FittingSearch {
    set: Arc<PreparedSet>,
    pub(super) module_count: usize,
    // Everything below is found at the start
    needs: Needs,
    module_indexes: Vec<usize>,
    // Those which do not give everything free modules could need
    incomplete: Vec<Vec<usize>>,
    // None of them is worse than another one
    found: Vec<AddedFitting>,
}
impl FittingSearch {
    pub(super) fn new(set: Arc<PreparedSet>) -> Self {
        let found = match set.fitting.is_enough() {
            true => vec![AddedFitting::new_empty(&set)],
            false => Vec::new(),
        };
        Self {
            needs: Needs::new(&set),
            set,
            module_count: 0,
            module_indexes: Vec::new(),
            incomplete: Vec::new(),
            found,
        }
    }
}

impl Worker<'_, '_> {
    /// Find ways to add CPU and powergrid to a set, which can make it better.
    pub(super) fn find_fitting(&mut self, mut fitting_search: FittingSearch) {
        if fitting_search.module_count > 0 && !self.can_add_fitting_modules(&fitting_search) {
            return;
        }
        let set = fitting_search.set.clone();
        let mut added = Vec::new();
        let incomplete = std::mem::take(&mut fitting_search.incomplete);
        match fitting_search.module_count {
            0 => {
                let (rig_indexes, module_indexes) =
                    (self.find_fitting_options(&set, &fitting_search.needs).into_iter())
                        .partition(|&index| self.plan.candidates[index].item.is_rig);
                fitting_search.module_indexes = module_indexes;
                self.add_fitting_rigs(&mut fitting_search, &rig_indexes, &mut added);
            }
            _ => {
                for indexes in incomplete {
                    self.add_fitting_module(&mut fitting_search, indexes, &mut added);
                }
            }
        }
        // The ones which take less go first
        added.sort_by(|a, b| b.slot_count.cmp(&a.slot_count).then(a.price.cmp(&b.price)));
        let known_count = fitting_search.found.len();
        for added in added {
            // Items with limits on their count can get in the way of free modules
            let is_worse = fitting_search.found.iter().any(|other| {
                other.is_covering(&added) && !other.indexes.iter().any(|&index| self.plan.get_type(index).is_limited)
            });
            if !is_worse {
                fitting_search.found.push(added);
            }
        }
        let new = fitting_search.found[known_count..].iter();
        self.search
            .add_tasks(new.map(|added| Task::AddedFitting(set.clone(), added.clone())));
        if !fitting_search.module_indexes.is_empty() && !fitting_search.incomplete.is_empty() {
            fitting_search.module_count += 1;
            self.search.add_tasks([Task::Fitting(fitting_search)]);
        }
    }
    // Checks if the set can still be better than the best known one after some of slots are taken,
    // even if there is enough of CPU and powergrid
    fn can_add_fitting_modules(&mut self, fitting_search: &FittingSearch) -> bool {
        let set = &fitting_search.set;
        let Some(slot_count) = set.slot_count.checked_sub(fitting_search.module_count) else {
            return false;
        };
        if set.dps >= self.search.get_min_dps() || set.basis.is_none() {
            return true;
        }
        let prices = (fitting_search.module_indexes.iter()).map(|&index| self.plan.candidates[index].item.price);
        let lowest_price = prices.min().unwrap_or(PValue::ZERO);
        let added = AddedFitting {
            indexes: Vec::new(),
            price: (0..fitting_search.module_count).fold(PValue::ZERO, |price, _| price + lowest_price),
            slot_count,
            fitting: set.fitting,
        };
        slot_count > 0 && self.has_chance(&Arc::new(SetSearch::new(set.clone(), added, self.plan.budget, false)))
    }
    fn add_fitting_rigs(
        &mut self,
        fitting_search: &mut FittingSearch,
        rig_indexes: &[usize],
        added: &mut Vec<AddedFitting>,
    ) {
        let (fit_uid, plan) = (self.fit_uid, self.plan);
        let mut indexes = fitting_search.set.set.indexes.clone();
        let fixed_count = indexes.len();
        if !self.fit(&indexes, &[]) || check_fitting(self.sol, fit_uid, plan, fitting_search, &[], added) {
            return;
        }
        self.sol.extend_opt_dmg_set(
            fit_uid,
            plan,
            &mut self.fitted,
            &mut indexes,
            rig_indexes,
            &mut |sol, indexes| match check_fitting(sol, fit_uid, plan, fitting_search, &indexes[fixed_count..], added)
            {
                true => Visit::Skip,
                false => Visit::Extend,
            },
        );
    }
    fn add_fitting_module(
        &mut self,
        fitting_search: &mut FittingSearch,
        indexes: Vec<usize>,
        added: &mut Vec<AddedFitting>,
    ) {
        let price = fitting_search.set.price + self.plan.get_price(&indexes);
        // The same modules can be added in any order, so pick just one
        let last = indexes
            .last()
            .and_then(|last| fitting_search.module_indexes.iter().position(|v| v == last));
        for position in last.unwrap_or(0)..fitting_search.module_indexes.len() {
            let index = fitting_search.module_indexes[position];
            let item = &self.plan.candidates[index].item;
            let is_repeated = last == Some(position) && !item.is_unlimited();
            if is_repeated || !self.plan.is_within_budget(price + item.price) {
                continue;
            }
            let indexes = [indexes.as_slice(), &[index]].concat();
            if self.fit(&fitting_search.set.set.indexes, &indexes)
                && self
                    .sol
                    .is_opt_dmg_fit_within_hard_limits(self.fit_uid, &self.plan.validation)
            {
                check_fitting(self.sol, self.fit_uid, self.plan, fitting_search, &indexes, added);
            }
        }
    }
    // Get candidates which give what is needed
    fn find_fitting_options(&mut self, set: &PreparedSet, needs: &Needs) -> Vec<usize> {
        let plan = self.plan;
        let related = set.set.related_fitting.as_deref().unwrap_or_default();
        let mut options = Vec::new();
        // Whether something takes CPU or powergrid by more than its own use, i.e. raises use of
        // other items or reduces output of the ship
        let mut is_cpu_taken = false;
        let mut is_powergrid_taken = false;
        for index in plan
            .iter_indexes(OptDmgRole::Fitting)
            .filter(|index| !related.contains(index))
        {
            if self.fit(&set.set.indexes, &[index])
                && let Some(item_uid) = self.fitted.get_last_uid()
            {
                let fitting = self.sol.get_opt_dmg_fitting(self.fit_uid, plan.fitting_rounding);
                let own_use = self.sol.get_opt_dmg_item_use(item_uid, plan.fitting_rounding);
                is_cpu_taken |= fitting.cpu + own_use.cpu < set.fitting.cpu - FITTING_TOLERANCE;
                is_powergrid_taken |= fitting.powergrid + own_use.powergrid < set.fitting.powergrid - FITTING_TOLERANCE;
                let get_given = |old: Value, new: Value| match (new - old).abs() > FITTING_TOLERANCE {
                    true => new - old,
                    false => Value::ZERO,
                };
                // With what it takes subtracted
                let given = OptDmgFitting {
                    cpu: get_given(set.fitting.cpu, fitting.cpu),
                    powergrid: get_given(set.fitting.powergrid, fitting.powergrid),
                };
                options.push((index, given));
            }
        }
        self.fit(&set.set.indexes, &[]);
        let rig_slot_count = self.sol.get_opt_dmg_rig_slot_count(self.fit_uid);
        // What gives one of resources can take another one, up to the point where it is needed too
        let is_short = |free: Value, need: Value, get_given: fn(&OptDmgFitting) -> Value| {
            let get_highest_taken = |is_rig: bool| {
                (options.iter())
                    .filter(|&&(index, _)| plan.candidates[index].item.is_rig == is_rig)
                    .map(|(_, given)| -get_given(given))
                    .fold(Value::ZERO, Value::max)
            };
            let taken_by_rigs = get_highest_taken(true) * PValue::from_usize(rig_slot_count);
            let taken_by_modules = (get_highest_taken(false) + need) * PValue::from_usize(set.slot_count);
            free < Value::ZERO || free < taken_by_rigs + taken_by_modules
        };
        // Several items can take more than one of them does times their count, when it is not just
        // their own use, e.g. drawbacks of rigs multiply each other
        let is_cpu_short = is_cpu_taken || is_short(set.fitting.cpu, needs.cpu, |given| given.cpu);
        let is_powergrid_short =
            is_powergrid_taken || is_short(set.fitting.powergrid, needs.powergrid, |given| given.powergrid);
        (options.into_iter())
            .filter(|(_, given)| {
                is_cpu_short && given.cpu > Value::ZERO || is_powergrid_short && given.powergrid > Value::ZERO
            })
            .map(|(index, _)| index)
            .collect()
    }
}

// Items should be fitted. Returns true if there is no use of anything else
fn check_fitting(
    sol: &mut SolCore,
    fit_uid: UFitId,
    plan: &OptDmgPlan,
    fitting_search: &mut FittingSearch,
    indexes: &[usize],
    added: &mut Vec<AddedFitting>,
) -> bool {
    let slot_count = sol.get_opt_dmg_slot_count(fit_uid);
    let fitting = sol.get_opt_dmg_fitting(fit_uid, plan.fitting_rounding);
    if fitting.is_enough() && !indexes.is_empty() {
        added.push(AddedFitting {
            indexes: indexes.to_vec(),
            price: plan.get_price(indexes),
            slot_count,
            fitting: fitting_search.needs.cap(fitting, slot_count),
        });
    }
    let is_complete = fitting_search.needs.are_covered(fitting, slot_count);
    if !is_complete {
        fitting_search.incomplete.push(indexes.to_vec());
    }
    is_complete
}
