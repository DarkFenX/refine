use std::sync::Arc;

use super::{
    reach::{FittingOption, Reach},
    set::{PreparedSet, SetSearch},
    task::Task,
    worker::Worker,
};
use crate::{
    PValue, Value,
    api::fit::opt_dmg::{
        measure::OptDmgRole,
        plan::OptDmgPlan,
        support::{FITTING_TOLERANCE, OptDmgFitting, OptDmgResource, OptDmgResources, Visit},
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
    reach: Reach,
    module_indexes: Vec<usize>,
    // Those which do not give everything free modules could need, but can with more items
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
            reach: Reach::new_unknown(),
            set,
            module_count: 0,
            module_indexes: Vec::new(),
            incomplete: Vec::new(),
            found,
        }
    }
    // Without free modules damage is always the same, so only something cheaper is better
    fn is_too_expensive(&self, price: PValue) -> bool {
        self.set.basis.is_none() && self.found.iter().any(|found| found.price <= price)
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
                if !self.fit(&set.set.indexes, &[]) {
                    return;
                }
                let resources = (self.sol).get_opt_dmg_resources(self.fit_uid, self.plan.fitting_rounding);
                let rig_slot_count = self.sol.get_opt_dmg_rig_slot_count(self.fit_uid);
                let options = self.find_fitting_options(&set, &fitting_search.needs, &resources, rig_slot_count);
                fitting_search.reach = Reach::new(&resources, &options);
                if !(fitting_search.reach).can_be_enough(&resources, rig_slot_count, set.slot_count) {
                    return;
                }
                let get_indexes = |is_rig: bool| {
                    (options.iter())
                        .filter(|option| option.is_rig == is_rig)
                        .map(|option| option.index)
                        .collect()
                };
                fitting_search.module_indexes = get_indexes(false);
                let rig_indexes: Vec<usize> = get_indexes(true);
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
        if set.dps >= self.search.get_min_dps() {
            return true;
        }
        // Without free modules, nothing can make it better
        if set.basis.is_none() {
            return false;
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
        let added_price = self.plan.get_price(&indexes);
        let price = fitting_search.set.price + added_price;
        // The same modules can be added in any order, so pick just one
        let last = indexes
            .last()
            .and_then(|last| fitting_search.module_indexes.iter().position(|v| v == last));
        for position in last.unwrap_or(0)..fitting_search.module_indexes.len() {
            let index = fitting_search.module_indexes[position];
            let item = &self.plan.candidates[index].item;
            let is_repeated = last == Some(position) && !item.is_unlimited();
            if is_repeated
                || !self.plan.is_within_budget(price + item.price)
                || fitting_search.is_too_expensive(added_price + item.price)
            {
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
    // Get candidates which give what is needed. The set should be fitted
    fn find_fitting_options(
        &mut self,
        set: &PreparedSet,
        needs: &Needs,
        resources: &OptDmgResources,
        rig_slot_count: usize,
    ) -> Vec<FittingOption> {
        let plan = self.plan;
        let related = set.set.related_fitting.as_deref().unwrap_or_default();
        let tolerance = FITTING_TOLERANCE.into_value();
        let mut options = Vec::new();
        // What gives one of resources can take another one, up to the point where it is needed too
        let mut cpu_taken = TakenResource::default();
        let mut powergrid_taken = TakenResource::default();
        for index in plan
            .iter_indexes(OptDmgRole::Fitting)
            .filter(|index| !related.contains(index))
        {
            if !self.fit(&set.set.indexes, &[index]) {
                continue;
            }
            let Some(item_uid) = self.fitted.get_last_uid() else {
                continue;
            };
            let option = FittingOption {
                index,
                is_rig: plan.candidates[index].item.is_rig,
                resources: self.sol.get_opt_dmg_resources(self.fit_uid, plan.fitting_rounding),
                own_use: self.sol.get_opt_dmg_item_use(item_uid, plan.fitting_rounding),
            };
            let max_count = match option.is_rig {
                true => rig_slot_count,
                false => set.slot_count,
            };
            // Several items can take more than one of them does times their count, when it is not
            // just their own use, e.g. drawbacks of rigs multiply each other
            let is_other_taken = |old: OptDmgResource, new: OptDmgResource, own_use: Value| {
                old.output - new.output > tolerance || new.used - own_use - old.used > tolerance
            };
            let is_cpu_taken = is_other_taken(resources.cpu, option.resources.cpu, option.own_use.cpu);
            let is_powergrid_taken = is_other_taken(
                resources.powergrid,
                option.resources.powergrid,
                option.own_use.powergrid,
            );
            let (taken_resources, count) = match is_cpu_taken || is_powergrid_taken {
                true if self.fit(&set.set.indexes, &vec![index; max_count]) => {
                    let taken_resources = self.sol.get_opt_dmg_resources(self.fit_uid, plan.fitting_rounding);
                    (taken_resources, 1)
                }
                _ => (option.resources, max_count),
            };
            cpu_taken.add(option.is_rig, resources.cpu, taken_resources.cpu, count, is_cpu_taken);
            powergrid_taken.add(
                option.is_rig,
                resources.powergrid,
                taken_resources.powergrid,
                count,
                is_powergrid_taken,
            );
            options.push(option);
        }
        self.fit(&set.set.indexes, &[]);
        let slot_count = PValue::from_usize(set.slot_count);
        let is_cpu_short = cpu_taken.is_short(set.fitting.cpu, needs.cpu * slot_count);
        let is_powergrid_short = powergrid_taken.is_short(set.fitting.powergrid, needs.powergrid * slot_count);
        options.retain(|option| {
            let free = option.resources.get_free();
            is_cpu_short && free.cpu - set.fitting.cpu > tolerance
                || is_powergrid_short && free.powergrid - set.fitting.powergrid > tolerance
        });
        options
    }
}

/// How much of CPU or powergrid all fitting items can take at most.
#[derive(Default)]
struct TakenResource {
    rigs: Taken,
    modules: Taken,
}
#[derive(Default)]
struct Taken {
    lost_output: Value,
    added_use: Value,
    /// Whether it is not just own use of items.
    is_other: bool,
}
impl TakenResource {
    // Takes what the fit has without an item, and with it. The difference is multiplied by the
    // count
    fn add(&mut self, is_rig: bool, old: OptDmgResource, new: OptDmgResource, count: usize, is_other: bool) {
        let count = PValue::from_usize(count);
        let taken = match is_rig {
            true => &mut self.rigs,
            false => &mut self.modules,
        };
        taken.lost_output = taken.lost_output.max((old.output - new.output) * count);
        taken.added_use = taken.added_use.max((new.used - old.used) * count);
        taken.is_other |= is_other;
    }
    fn is_short(&self, free: Value, need: Value) -> bool {
        let taken = [&self.rigs, &self.modules]
            .into_iter()
            .fold(need, |sum, taken| sum + taken.lost_output + taken.added_use);
        // If both kinds change use of other items, they take more together than separately
        free < Value::ZERO || free < taken || self.rigs.is_other && self.modules.is_other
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
    let resources = sol.get_opt_dmg_resources(fit_uid, plan.fitting_rounding);
    let fitting = resources.get_free();
    if fitting.is_enough() && !indexes.is_empty() {
        added.push(AddedFitting {
            indexes: indexes.to_vec(),
            price: plan.get_price(indexes),
            slot_count,
            fitting: fitting_search.needs.cap(fitting, slot_count),
        });
    }
    let is_complete = fitting_search.needs.are_covered(fitting, slot_count);
    if !is_complete && fitting_search.reach.can_be_enough(&resources, 0, slot_count) {
        fitting_search.incomplete.push(indexes.to_vec());
    }
    is_complete
}
