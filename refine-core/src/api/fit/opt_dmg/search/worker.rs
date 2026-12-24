use std::sync::Arc;

use itertools::Itertools;
use smallvec::SmallVec;

use super::{
    basis::{SearchBasis, SearchTables},
    columns::Columns,
    formula::{AttrMults, Formula, Grades, MAX_ATTRS, add_margin},
    items::SearchItem,
    limits::Limits,
    prices::PriceCache,
    space::{Room, SearchSpace},
};
use crate::{
    PValue, Value,
    api::fit::opt_dmg::{
        plan::OptDmgPlan,
        result::OptDmgResult,
        run::{OptDmgSearch, SearchTask, SetSearch},
        support::OptDmgFitted,
    },
    sol::SolCore,
    ud::UFitId,
};

/// Goes through sets of modules, using formulas. Only sets which can be the best ones are fitted.
pub(in crate::api::fit::opt_dmg) struct SearchWorker<'a, 'p> {
    sol: &'a mut SolCore,
    fit_uid: UFitId,
    plan: &'a OptDmgPlan,
    all: &'a OptDmgSearch<'p>,
    search: &'a Arc<SetSearch>,
    basis: &'a SearchBasis,
    tables: &'a SearchTables,
    space: &'a SearchSpace,
    split: usize,
    // Positions of items which are in slots already
    set: Vec<usize>,
    // How many modules of each kind have to be added
    left: Vec<usize>,
    fitted: &'a mut OptDmgFitted,
    limits: Limits,
    formula: &'a Formula,
    // For every count of items of the set
    set_columns: Vec<Columns>,
    set_mults: Vec<AttrMults>,
    // Reused between calculations
    columns: Columns,
    price_caches: &'a mut [PriceCache],
}

/// What a worker keeps between searches which have the same tables.
#[derive(Default)]
pub(in crate::api::fit::opt_dmg) struct SearchCache {
    tables: Option<Arc<SearchTables>>,
    // [formula]
    prices: Vec<PriceCache>,
}
impl SearchCache {
    fn prepare(&mut self, search: &SetSearch) -> &mut [PriceCache] {
        if !(self.tables.as_ref()).is_some_and(|tables| Arc::ptr_eq(tables, &search.tables)) {
            self.tables = Some(search.tables.clone());
            self.prices.clear();
            self.prices
                .resize_with(search.get_basis().formulas.get_count(), PriceCache::default);
        }
        &mut self.prices
    }
}

impl<'a, 'p> SearchWorker<'a, 'p> {
    pub(in crate::api::fit::opt_dmg) fn new(
        sol: &'a mut SolCore,
        fit_uid: UFitId,
        plan: &'a OptDmgPlan,
        all: &'a OptDmgSearch<'p>,
        search: &'a Arc<SetSearch>,
        fitted: &'a mut OptDmgFitted,
        cache: &'a mut SearchCache,
    ) -> Self {
        let basis = search.get_basis();
        let slot_count = search.get_slot_count();
        let columns = Columns::new(basis.items.attr_count, slot_count);
        Self {
            sol,
            fit_uid,
            plan,
            all,
            search,
            basis,
            tables: &search.tables,
            space: &search.tables.space,
            split: 0,
            set: Vec::with_capacity(slot_count),
            left: vec![0; search.tables.space.kinds.len()],
            fitted,
            limits: Limits::new(basis.items.attr_count),
            formula: basis.formulas.get(0),
            set_columns: vec![columns.clone(); slot_count + 1],
            set_mults: vec![[PValue::ONE; MAX_ATTRS]; slot_count + 1],
            columns,
            price_caches: cache.prepare(search),
        }
    }
    pub(in crate::api::fit::opt_dmg) fn process(&mut self, task: SearchTask) {
        match task {
            SearchTask::Start => self.start(),
            SearchTask::Extend { split, set, from, .. } => {
                let mut room = self.start_split(split);
                for position in set {
                    self.add_item(position);
                    room = room.take(self.get_item(position));
                }
                if !self.is_stopped() && self.can_improve(from, room) {
                    self.extend(from, room);
                }
            }
        }
    }
    fn is_stopped(&self) -> bool {
        self.search.is_stopped() || self.all.is_stopped()
    }
    /// Checks if there can be something better than the best known set.
    pub(in crate::api::fit::opt_dmg) fn has_chance(&mut self) -> bool {
        (0..self.space.splits.len()).any(|split| {
            let room = self.start_split(split);
            self.can_improve(0, room)
        })
    }
    fn start(&mut self) {
        let mut splits = Vec::with_capacity(self.space.splits.len());
        for split in 0..self.space.splits.len() {
            let room = self.start_split(split);
            if self.can_improve(0, room) {
                splits.push((self.calc_highest_dps(), split));
            }
        }
        // Most of searches end here once a good set is known
        if splits.is_empty() {
            return;
        }
        self.find_first_set();
        let min_dps = self.all.get_min_dps();
        splits.retain(|&(highest_dps, _)| highest_dps >= min_dps);
        self.all.add_search_tasks(
            self.search,
            splits.into_iter().map(|(highest_dps, split)| SearchTask::Extend {
                split,
                set: Vec::new(),
                from: 0,
                highest_dps,
            }),
        );
    }
    fn start_split(&mut self, split: usize) -> Room {
        self.split = split;
        self.formula = self.basis.formulas.get(self.tables.formula_indexes[split]);
        self.set.clear();
        self.left.clone_from(&self.space.splits[split].counts);
        self.search.room
    }
    // Go through everything which can be added to the current set, with items from the position on.
    // It should be known that this position can improve the best set
    fn extend(&mut self, from: usize, room: Room) {
        let slots_left = self.left.iter().sum::<usize>();
        if slots_left == 1 {
            self.fill_last_slot(from, room);
            return;
        }
        let mut min_dps = self.all.get_min_dps();
        let mut end = self.find_end(from + 1, self.space.items.len(), room);
        let mut position = from;
        while position < end && !self.is_stopped() {
            // Fewer items are good enough once a better set is found
            let new_min_dps = self.all.get_min_dps();
            if new_min_dps > min_dps {
                min_dps = new_min_dps;
                end = self.find_end(position, end, room);
                continue;
            }
            if self.can_add_item(position, room) {
                self.add_item(position);
                // Any count of non-mutated items can be used
                let next = match self.get_item(position).is_unlimited {
                    true => position,
                    false => position + 1,
                };
                let next_room = room.take(self.get_item(position));
                if self.can_improve(next, next_room) {
                    match self.all.needs_tasks() && slots_left > 3 {
                        true => self.all.add_search_tasks(
                            self.search,
                            std::iter::once(SearchTask::Extend {
                                split: self.split,
                                set: self.set.clone(),
                                from: next,
                                // Whoever waits for tasks takes it right away
                                highest_dps: PValue::MAX,
                            }),
                        ),
                        false => self.extend(next, next_room),
                    }
                }
                self.set.pop();
                self.left[self.space.items[position].kind] += 1;
            }
            position += 1;
        }
    }
    fn fill_last_slot(&mut self, from: usize, room: Room) {
        for position in from..self.space.items.len() {
            if self.can_add_item(position, room) && self.calc_last_dps(position) >= self.all.get_min_dps() {
                self.set.push(position);
                self.check_set();
                self.set.pop();
                if self.is_stopped() {
                    return;
                }
            }
        }
    }
    // Get stat of the set with one more item
    fn calc_last_dps(&mut self, position: usize) -> PValue {
        let count = self.set.len();
        let grades = &self.get_item(position).grades;
        self.columns.copy_from(&self.set_columns[count]);
        self.columns.add_module(grades);
        let mut mults = self.set_mults[count];
        for attr in self.formula.iter_attrs().filter(|attr| grades[attr.attr] != 0) {
            mults[attr.attr] = attr.calc_mult(self.columns.get(attr.attr));
        }
        add_margin(self.formula.calc(&mults))
    }
    // Items are ordered in such a way that possible improvement only goes down, so there is a
    // position after which nothing is good enough
    fn find_end(&mut self, from: usize, to: usize, room: Room) -> usize {
        let (mut low, mut high) = (from, to);
        while low < high {
            let middle = low.midpoint(high);
            match self.can_improve(middle, room) {
                true => low = middle + 1,
                false => high = middle,
            }
        }
        low
    }
    // Checks if the best set could be improved by adding items from the position on to the current
    // set. Can return true when it's not possible, but never the other way around
    fn can_improve(&mut self, from: usize, room: Room) -> bool {
        if from >= self.space.items.len() || !self.limits.set(self.space, &self.left, from, room) {
            return false;
        }
        let min_dps = self.all.get_min_dps();
        let mults = self.calc_highest_mults();
        let spare = add_margin(self.formula.calc(&mults)) - min_dps;
        if spare < Value::ZERO {
            return false;
        }
        let formula_index = self.tables.formula_indexes[self.split];
        let Some(prices) = self
            .tables
            .get_prices(self.basis, formula_index, self.search.get_slot_count())
        else {
            return true;
        };
        prices.can_reach(
            &mut self.price_caches[formula_index],
            self.space,
            self.formula,
            &self.limits,
            &self.set_columns[self.set.len()],
            &mults,
            &self.left,
            from,
            room,
            min_dps,
            spare,
        )
    }
    fn get_item(&self, position: usize) -> &'a SearchItem {
        &self.basis.items.list[self.space.items[position].index]
    }
    fn can_add_item(&self, position: usize, room: Room) -> bool {
        let space_item = &self.space.items[position];
        let item = self.get_item(position);
        self.left[space_item.kind] > 0
            // The first pass finds out if CPU and powergrid matter at all, and there can be a way
            // to get more of them
            && match self.space.has_resources {
                true => room.has_place_for(item),
                false => item.price <= room.money,
            }
            // Otherwise one of better items can be used instead
            && space_item.better.iter().all(|better| self.set.contains(better))
    }
    fn add_item(&mut self, position: usize) {
        let item = self.get_item(position);
        let count = self.set.len();
        let (columns, next_columns) = self.set_columns.split_at_mut(count + 1);
        next_columns[0].copy_from(&columns[count]);
        next_columns[0].add_module(&item.grades);
        let mut mults = self.set_mults[count];
        for attr in self.formula.iter_attrs().filter(|attr| item.grades[attr.attr] != 0) {
            mults[attr.attr] = attr.calc_mult(next_columns[0].get(attr.attr));
        }
        self.set_mults[count + 1] = mults;
        self.left[self.space.items[position].kind] -= 1;
        self.set.push(position);
    }
    // Positions of fixed candidates and the current set in the plan
    fn iter_indexes(&self) -> impl Iterator<Item = usize> {
        (self.search.iter_fixed()).chain(self.set.iter().map(|&position| self.get_item(position).index))
    }
    // Real modules
    fn fit_set(&mut self) -> bool {
        let indexes = self.iter_indexes().collect_vec();
        self.sol
            .set_opt_dmg_fitted(self.fit_uid, &self.plan.candidates, self.fitted, indexes.into_iter())
    }
    fn calc_set_dps(&self) -> PValue {
        let grades: SmallVec<[&Grades; 8]> = self
            .set
            .iter()
            .map(|&position| &self.get_item(position).grades)
            .collect();
        add_margin(self.basis.formulas.calc(&grades))
    }
    // First set
    // Finds a good set quickly, regardless of splits
    fn find_first_set(&mut self) {
        let slot_count = self.search.get_slot_count();
        let mut best = (PValue::ZERO, Vec::new());
        // Items which are strong alone can take too much from the rest, so try to share it
        for part_count in 1..=slot_count {
            self.set.clear();
            let mut room = self.search.room;
            for slot in 0..slot_count {
                let slots_left = PValue::from_usize(slot_count - slot);
                let limit = Room {
                    money: room.money / slots_left.min(PValue::from_usize(part_count)),
                    cpu: room.cpu / slots_left,
                    powergrid: room.powergrid / slots_left,
                };
                let position = (0..self.space.items.len()).find(|&position| self.can_have_item(position, limit));
                if let Some(position) = position {
                    room = room.take(self.get_item(position));
                    self.set.push(position);
                }
            }
            self.update_first_set(&mut best);
        }
        // Replace single items while it helps
        loop {
            let (old_dps, set) = best.clone();
            for slot in 0..set.len() {
                self.set.clear();
                let mut room = self.search.room;
                for (_, &position) in set.iter().enumerate().filter(|&(index, _)| index != slot) {
                    room = room.take(self.get_item(position));
                    self.set.push(position);
                }
                let mut weak_grades = WeakGrades::default();
                for position in 0..self.space.items.len() {
                    let grades = &self.get_item(position).grades;
                    if self.can_have_item(position, room) && !weak_grades.have_better(grades) {
                        self.set.push(position);
                        self.update_first_set(&mut best);
                        self.set.pop();
                        weak_grades.add(grades);
                    }
                }
            }
            if best.0 <= old_dps {
                break;
            }
        }
        self.set = best.1;
        if self.fit_set() {
            self.add_result();
        }
    }
    fn update_first_set(&mut self, best: &mut (PValue, Vec<usize>)) {
        let dps = self.calc_set_dps();
        if dps > best.0 {
            *best = (dps, self.set.clone());
        }
    }
    fn can_have_item(&self, position: usize, room: Room) -> bool {
        let item = self.get_item(position);
        room.has_place_for(item) && (item.is_unlimited || !self.set.contains(&position))
    }
    // Current set would be the best one, if it can be fitted
    fn check_set(&mut self) {
        if !self.fit_set() {
            return;
        }
        // For damage over time, the formula can be higher than the stat
        if self.plan.stat.is_over_time() {
            let dps = self.sol.get_opt_dmg_stat(self.fit_uid, &self.plan.stat);
            if dps < self.all.get_min_dps() {
                return;
            }
        }
        // Some of items which were not considered could be better
        if !self.add_result() && !self.space.has_resources {
            self.search.stop();
        }
    }
    // Real modules should be fitted. Returns false if there is not enough of CPU or powergrid
    fn add_result(&mut self) -> bool {
        // Limits which are not a part of formulas do not depend on how much CPU and powergrid is
        // left, so such a set is just skipped
        if !self
            .sol
            .is_opt_dmg_fit_within_hard_limits(self.fit_uid, &self.plan.validation)
        {
            return true;
        }
        if !self.sol.has_opt_dmg_enough_fitting(self.fit_uid, &self.plan.validation) {
            return false;
        }
        let dps = self.sol.get_opt_dmg_stat(self.fit_uid, &self.plan.stat);
        self.all
            .add_result(OptDmgResult::new(self.plan, self.iter_indexes(), dps));
        true
    }
    // Limits should be set for the current set
    fn calc_highest_dps(&mut self) -> PValue {
        let mults = self.calc_highest_mults();
        add_margin(self.formula.calc(&mults))
    }
    // Get what attributes multiply their parts of the stat by with limits in the remaining slots
    fn calc_highest_mults(&mut self) -> AttrMults {
        let count = self.set.len();
        let mut mults = self.set_mults[count];
        for attr in self.formula.iter_attrs() {
            let grades = self.limits.get(attr.attr);
            if !grades.is_empty() {
                self.columns.merge(&self.set_columns[count], attr.attr, grades);
                mults[attr.attr] = attr.calc_mult(self.columns.get(attr.attr));
            }
        }
        mults
    }
}

/// Grades of items which are not good enough for a slot. Items which are not better than one of
/// them in anything are not good enough as well.
#[derive(Default)]
struct WeakGrades(SmallVec<[Grades; 8]>);
impl WeakGrades {
    fn have_better(&self, grades: &Grades) -> bool {
        self.0
            .iter()
            .any(|weak_grades| weak_grades.iter().zip(grades).all(|(weak, grade)| weak >= grade))
    }
    fn add(&mut self, grades: &Grades) {
        self.0.push(*grades);
    }
}
