use itertools::Itertools;

use super::{
    formula::Grade,
    items::{SearchItem, SearchItems},
};
use crate::{PValue, Value, api::fit::opt_dmg::support::OptDmgFitting};

// Limits are stored for this many parts of the list of items
const PARTS: usize = 16;
// Prices are summed up in different order than when a set is checked against the budget
const MONEY_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-12);
// Everything can be free, and some number is needed to divide by it
const MIN_TYPICAL: PValue = PValue::from_finite_f64_clamped(f64::MIN_POSITIVE);
// Resource use is rounded to 2 digits by validations
const RESOURCE_TOLERANCE: Value = Value::from_f64_clamped(0.02);

/// What tables of a search depend on.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::api::fit::opt_dmg) struct SpaceKey {
    slot_count: usize,
    has_resources: bool,
    // Resources which are always enough do not limit anything
    is_cpu_scarce: bool,
    is_powergrid_scarce: bool,
}
impl SpaceKey {
    pub(in crate::api::fit::opt_dmg) fn new(
        search_items: &SearchItems,
        slot_count: usize,
        room: Room,
        has_resources: bool,
    ) -> Self {
        let is_scarce =
            |highest_use: Value, free: Value| has_resources && highest_use * PValue::from_usize(slot_count) > free;
        Self {
            slot_count,
            has_resources,
            is_cpu_scarce: is_scarce(search_items.highest_cpu, room.cpu),
            is_powergrid_scarce: is_scarce(search_items.highest_powergrid, room.powergrid),
        }
    }
}

/// Candidates which take part in a search, and tables with their best values.
///
/// It does not depend on how much money, CPU and powergrid there is, so searches with the same
/// fixed candidates share it. Positions are the ones in the list of items here, not in the basis.
pub(in crate::api::fit::opt_dmg) struct SearchSpace {
    pub(in crate::api::fit::opt_dmg) key: SpaceKey,
    pub(super) items: Vec<SpaceItem>,
    pub(super) kinds: Vec<SpaceKind>,
    pub(super) splits: Vec<Split>,
    /// Whether CPU and powergrid use is taken into account.
    pub(super) has_resources: bool,
    // The first one is always money
    constraints: Vec<Constraint>,
}
impl SearchSpace {
    /// The whole budget is only used as a scale.
    pub(in crate::api::fit::opt_dmg) fn new(search_items: &SearchItems, key: SpaceKey, budget: PValue) -> Self {
        let slot_count = key.slot_count;
        let items = make_items(search_items, slot_count, key.has_resources);
        let get_scale = |typical: PValue| PValue::ONE / typical.max(MIN_TYPICAL);
        // Half of what the most demanding items can take
        let get_resource_scale = |highest_use: Value| {
            let typical = highest_use * PValue::from_usize(slot_count) / Value::TWO;
            get_scale(PValue::from_finite_value_clamped(typical))
        };
        let mut constraints = vec![Constraint {
            money: PValue::ONE,
            cpu: PValue::ZERO,
            powergrid: PValue::ZERO,
            scale: get_scale(budget),
        }];
        if key.is_cpu_scarce {
            constraints.push(Constraint {
                money: PValue::ZERO,
                cpu: PValue::ONE,
                powergrid: PValue::ZERO,
                scale: get_resource_scale(search_items.highest_cpu),
            });
        }
        if key.is_powergrid_scarce {
            constraints.push(Constraint {
                money: PValue::ZERO,
                cpu: PValue::ZERO,
                powergrid: PValue::ONE,
                scale: get_resource_scale(search_items.highest_powergrid),
            });
        }
        let kinds = (0..search_items.kinds.len())
            .map(|kind| SpaceKind::new(search_items, &items, &constraints, kind, slot_count))
            .collect_vec();
        Self {
            key,
            splits: make_splits(search_items, &kinds, slot_count),
            items,
            kinds,
            has_resources: key.has_resources,
            constraints,
        }
    }
    pub(super) fn get_constraints(&self) -> &[Constraint] {
        &self.constraints
    }
    // Get part of the item list which includes all items from the position on
    fn get_part(&self, from: usize) -> usize {
        from * PARTS / self.items.len()
    }
    /// Get the lowest need for each count of items of a kind, from the position on, starting from 0
    /// items. Counts which are higher than count of items are not there.
    pub(super) fn get_lowest_needs(&self, kind: usize, constraint: usize, from: usize) -> &[Value] {
        &self.kinds[kind].lowest_needs[constraint][self.get_part(from)]
    }
    /// Get the highest grade of a kind at a rank, for items from the position on.
    ///
    /// N-th grade is such that there are n different items which have at least that, and which fit
    /// into the constraint together.
    pub(super) fn get_rank_grade(
        &self,
        kind: usize,
        constraint: usize,
        attr_index: usize,
        rank: usize,
        from: usize,
        room: Value,
    ) -> Grade {
        let steps = &self.kinds[kind].ranks[constraint][attr_index][self.get_part(from)][rank];
        // Checks for NaN in ordered comparison make this search a lot slower, so use plain floats
        let room = room.into_f64();
        match steps.partition_point(|&(need, _)| need.into_f64() <= room) {
            0 => 0,
            count => steps[count - 1].1,
        }
    }
}

pub(super) struct SpaceItem {
    /// Position in items of the basis.
    pub(super) index: usize,
    pub(super) kind: usize,
    /// Positions of items which are not worse in anything. The item is worth using only when all of
    /// them are used already.
    pub(super) better: Vec<usize>,
}

/// Way to share slots between kinds.
pub(super) struct Split {
    /// How many modules of each kind there are.
    pub(super) counts: Vec<usize>,
    /// How many modules have each of set bonuses.
    pub(super) set_counts: Vec<usize>,
}

/// Money and resources which are left for the remaining slots.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct Room {
    pub(super) money: Value,
    pub(super) cpu: Value,
    pub(super) powergrid: Value,
}

impl Room {
    pub(in crate::api::fit::opt_dmg) fn new(money: Value, resources: OptDmgFitting) -> Self {
        Self {
            money: money * (PValue::ONE + MONEY_TOLERANCE),
            cpu: resources.cpu + RESOURCE_TOLERANCE,
            powergrid: resources.powergrid + RESOURCE_TOLERANCE,
        }
    }
    pub(super) fn has_place_for(&self, item: &SearchItem) -> bool {
        item.price <= self.money && item.cpu <= self.cpu && item.powergrid <= self.powergrid
    }
    /// Get what is left after an item is added.
    pub(super) fn take(&self, item: &SearchItem) -> Self {
        Self {
            money: self.money - item.price,
            cpu: self.cpu - item.cpu,
            powergrid: self.powergrid - item.powergrid,
        }
    }
}

/// Weighted sum of money and resources, which is limited for a set.
pub(super) struct Constraint {
    pub(super) money: PValue,
    pub(super) cpu: PValue,
    pub(super) powergrid: PValue,
    /// Turns a typical amount of it into 1.
    pub(super) scale: PValue,
}
impl Constraint {
    pub(super) fn get_need(&self, item: &SearchItem) -> Value {
        item.price * self.money + item.cpu * self.cpu + item.powergrid * self.powergrid
    }
    #[inline]
    pub(super) fn get_room(&self, room: Room) -> Value {
        room.money * self.money + room.cpu * self.cpu + room.powergrid * self.powergrid
    }
}

// How much is needed to have a grade, both ascending
type RankSteps = Vec<(Value, Grade)>;

pub(super) struct SpaceKind {
    /// Attributes with regular grades.
    pub(super) attrs: Vec<usize>,
    // How many items can be in a set
    limit: usize,
    // [constraint][attribute of the kind][part of the item list][rank]
    ranks: Vec<Vec<Vec<Vec<RankSteps>>>>,
    // [constraint][part of the item list][count of items]
    lowest_needs: Vec<Vec<Vec<Value>>>,
}
impl SpaceKind {
    fn new(
        search_items: &SearchItems,
        items: &[SpaceItem],
        constraints: &[Constraint],
        kind: usize,
        slot_count: usize,
    ) -> Self {
        let kind_items = items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.kind == kind)
            .map(|(position, item)| (position, &search_items.list[item.index]))
            .collect_vec();
        let attrs = search_items.kinds[kind]
            .iter()
            .copied()
            .filter(|&attr| attr < search_items.attr_count)
            .collect_vec();
        let is_in_part = |position: usize, part: usize| position >= (part * items.len()).div_ceil(PARTS);
        let ranks = constraints
            .iter()
            .map(|constraint| {
                attrs
                    .iter()
                    .map(|&attr| {
                        let by_grade = kind_items
                            .iter()
                            .sorted_by(|(_, a), (_, b)| b.grades[attr].cmp(&a.grades[attr]))
                            .collect_vec();
                        (0..PARTS)
                            .map(|part| {
                                let part_items = by_grade
                                    .iter()
                                    .filter(|(position, _)| is_in_part(*position, part))
                                    .map(|(_, item)| *item);
                                make_rank_steps(part_items, constraint, attr, slot_count)
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        let lowest_needs = constraints
            .iter()
            .map(|constraint| {
                (0..PARTS)
                    .map(|part| {
                        let mut lowest = LowestNeeds::new(slot_count);
                        for (_, item) in kind_items.iter().filter(|(position, _)| is_in_part(*position, part)) {
                            lowest.add(item, constraint);
                        }
                        lowest.get_totals()
                    })
                    .collect()
            })
            .collect();
        Self {
            attrs,
            limit: match kind_items.iter().any(|(_, item)| item.is_unlimited) {
                true => slot_count,
                false => kind_items.len(),
            },
            ranks,
            lowest_needs,
        }
    }
}

// The lowest needs of items, ascending. There are no more of them than slots
struct LowestNeeds {
    needs: Vec<Value>,
    slot_count: usize,
}
impl LowestNeeds {
    fn new(slot_count: usize) -> Self {
        Self {
            needs: Vec::with_capacity(slot_count + 1),
            slot_count,
        }
    }
    fn add(&mut self, item: &SearchItem, constraint: &Constraint) {
        let need = constraint.get_need(item);
        let count = match item.is_unlimited {
            true => self.slot_count,
            false => 1,
        };
        for _ in 0..count {
            let index = self.needs.partition_point(|&v| v <= need);
            if index >= self.slot_count {
                break;
            }
            self.needs.insert(index, need);
            self.needs.truncate(self.slot_count);
        }
    }
    // For each count of items
    fn get_totals(&self) -> Vec<Value> {
        let mut total = Value::ZERO;
        std::iter::once(total)
            .chain(self.needs.iter().map(|&need| {
                total += need;
                total
            }))
            .collect()
    }
}

fn make_items(search_items: &SearchItems, slot_count: usize, has_resources: bool) -> Vec<SpaceItem> {
    let is_better = |a: &SearchItem, b: &SearchItem| {
        a.price <= b.price
            && (!has_resources || (a.cpu <= b.cpu && a.powergrid <= b.powergrid))
            && a.grades.iter().zip(&b.grades).all(|(a, b)| a >= b)
            && (!a.is_limited || a.type_index == b.type_index)
    };
    let mut items: Vec<SpaceItem> = Vec::with_capacity(search_items.list.len());
    'items: for (index, item) in search_items.list.iter().enumerate() {
        // Those which were dropped do not have to be checked: what is better than them is better
        // than this one too
        let mut better = Vec::new();
        for (position, other) in items.iter().enumerate() {
            let other_item = &search_items.list[other.index];
            if is_better(other_item, item) {
                better.push(position);
                // There is always something better to use
                if other_item.is_unlimited || better.len() >= slot_count {
                    continue 'items;
                }
            }
        }
        items.push(SpaceItem {
            index,
            kind: item.kind,
            better,
        });
    }
    items
}

fn make_rank_steps<'a>(
    items_by_grade: impl Iterator<Item = &'a SearchItem>,
    constraint: &Constraint,
    attr: usize,
    slot_count: usize,
) -> Vec<RankSteps> {
    let mut ranks: Vec<RankSteps> = vec![Vec::new(); slot_count];
    // Of items which have at least the current grade
    let mut lowest = LowestNeeds::new(slot_count);
    for item in items_by_grade {
        lowest.add(item, constraint);
        let mut total = Value::ZERO;
        for (steps, &need) in ranks.iter_mut().zip(&lowest.needs) {
            total += need;
            if steps.last().is_none_or(|&(last_total, _)| total < last_total) {
                steps.push((total, item.grades[attr]));
            }
        }
    }
    for steps in ranks.iter_mut() {
        steps.reverse();
    }
    ranks
}

fn make_splits(search_items: &SearchItems, kinds: &[SpaceKind], slot_count: usize) -> Vec<Split> {
    let mut all_counts = vec![Vec::with_capacity(kinds.len())];
    for kind in kinds {
        all_counts = all_counts
            .into_iter()
            .flat_map(|counts: Vec<usize>| {
                let slots_left = slot_count - counts.iter().sum::<usize>();
                (0..=kind.limit.min(slots_left)).map(move |count| {
                    let mut counts = counts.clone();
                    counts.push(count);
                    counts
                })
            })
            .collect();
    }
    let set_attrs = search_items.attr_count..search_items.values.len();
    all_counts
        .into_iter()
        .filter(|counts| counts.iter().any(|&count| count > 0))
        .map(|counts| Split {
            set_counts: (set_attrs.clone())
                .map(|attr| {
                    (counts.iter().zip(&search_items.kinds))
                        .filter(|(_, attrs)| attrs.contains(&attr))
                        .map(|(count, _)| count)
                        .sum()
                })
                .collect(),
            counts,
        })
        .collect()
}
