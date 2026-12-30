use std::{
    cmp::Reverse,
    sync::{Arc, Mutex},
};

use itertools::Itertools;

use super::{
    basis::SearchInput,
    formula::{Grade, Grades, MAX_ATTRS},
    space::{SearchSpace, SpaceKey},
    stand_in::{StandInAttr, StandIns},
};
use crate::{PValue, Value, api::fit::opt_dmg::measure::OptDmgAlone};

/// Module the search can pick.
#[derive(Clone)]
pub(in crate::api::fit::opt_dmg) struct SearchCandidate {
    /// Position in the plan.
    pub(in crate::api::fit::opt_dmg) index: usize,
    // It can be measured with some fixed candidates
    pub(in crate::api::fit::opt_dmg) alone: OptDmgAlone,
}

/// Modules the search picks from.
///
/// Most of sets have the same ones, and the same attributes matter. So, what depends only on that
/// is made once.
pub(in crate::api::fit::opt_dmg) struct SearchCandidates {
    // In the same order as in the plan
    pub(in crate::api::fit::opt_dmg) list: Vec<SearchCandidate>,
    // One for each set of attributes which matter
    items: Mutex<Vec<Arc<SearchItems>>>,
}

impl SearchCandidates {
    pub(in crate::api::fit::opt_dmg) fn new(list: Vec<SearchCandidate>) -> Self {
        Self {
            list,
            items: Mutex::new(Vec::new()),
        }
    }
    pub(in crate::api::fit::opt_dmg) fn has(&self, index: usize) -> bool {
        self.list
            .binary_search_by_key(&index, |candidate| candidate.index)
            .is_ok()
    }
}

/// Candidates, as the search sees them.
pub(super) struct SearchItems {
    attrs: Vec<StandInAttr>,
    /// Value of each grade, for each of attributes.
    pub(super) values: Vec<Vec<Value>>,
    /// The strongest alone first.
    pub(super) list: Vec<SearchItem>,
    /// Attributes which are improved by items of each kind.
    pub(super) kinds: Vec<Vec<usize>>,
    /// Count of attributes which are not set bonuses, those go first.
    pub(super) attr_count: usize,
    /// What an item can take at most.
    pub(super) highest_cpu: Value,
    pub(super) highest_powergrid: Value,
    // Made when they are needed
    spaces: Mutex<Vec<Arc<SearchSpace>>>,
}
impl SearchItems {
    /// The whole budget is only used as a scale.
    pub(super) fn get_space(&self, key: SpaceKey, budget: PValue) -> Arc<SearchSpace> {
        let mut spaces = self.spaces.lock().unwrap();
        if let Some(space) = spaces.iter().find(|space| space.key == key) {
            return space.clone();
        }
        let space = Arc::new(SearchSpace::new(self, key, budget));
        spaces.push(space.clone());
        space
    }
}

pub(super) struct SearchItem {
    /// Position in the plan.
    pub(super) index: usize,
    pub(super) type_index: usize,
    /// Smooth stat with nothing else.
    pub(super) dps: PValue,
    pub(super) is_unlimited: bool,
    /// Whether there is a limit on count of its type or group.
    pub(super) is_limited: bool,
    pub(super) price: Value,
    pub(super) cpu: Value,
    pub(super) powergrid: Value,
    pub(super) grades: Grades,
    /// Items of the same kind improve the same attributes.
    pub(super) kind: usize,
}

/// Get items for attributes stand-ins have. Returns nothing if some of candidates have values which
/// are worse than the neutral one.
pub(super) fn get_search_items(input: &SearchInput, stand_ins: &StandIns) -> Option<Arc<SearchItems>> {
    if stand_ins.attrs.len() > MAX_ATTRS {
        return None;
    }
    let mut all_items = input.candidates.items.lock().unwrap();
    if let Some(items) = all_items.iter().find(|items| items.attrs == stand_ins.attrs) {
        return Some(items.clone());
    }
    let items = Arc::new(make_search_items(input, stand_ins)?);
    all_items.push(items.clone());
    Some(items)
}

fn make_search_items(input: &SearchInput, stand_ins: &StandIns) -> Option<SearchItems> {
    let candidates = &input.candidates.list;
    let candidate_values = candidates
        .iter()
        .map(|candidate| {
            let type_attrs = &input.plan.get_type(candidate.index).attrs;
            stand_ins.get_candidate_values(type_attrs, &candidate.alone)
        })
        .collect_vec();
    let values = (stand_ins.attrs.iter().enumerate())
        .map(|(index, attr)| get_attr_values(attr, candidate_values.iter().map(|values| values[index])))
        .collect::<Option<Vec<_>>>()?;
    let get_grades = |candidate_values: &[Value]| {
        let mut grades = [0; MAX_ATTRS];
        for ((grade, value), values) in grades.iter_mut().zip(candidate_values).zip(&values) {
            // They go from the neutral value to the best one, which can be lower
            let is_growing = values.first() < values.last();
            *grade = values.partition_point(|v| match is_growing {
                true => v < value,
                false => v > value,
            }) as Grade;
        }
        grades
    };
    let get_item = |index: usize| &input.plan.candidates[index].item;
    let mut kinds = Vec::new();
    let list = (candidates.iter().zip(&candidate_values))
        .sorted_by_key(|(candidate, _)| (Reverse(candidate.alone.dps), get_item(candidate.index).price))
        .map(|(candidate, candidate_values)| {
            let grades = get_grades(candidate_values);
            let improved = (0..grades.len()).filter(|&attr| grades[attr] > 0).collect_vec();
            let kind = kinds.iter().position(|kind| *kind == improved).unwrap_or_else(|| {
                kinds.push(improved);
                kinds.len() - 1
            });
            let item = get_item(candidate.index);
            SearchItem {
                index: candidate.index,
                type_index: input.plan.candidates[candidate.index].type_index,
                dps: candidate.alone.dps,
                is_unlimited: item.is_unlimited(),
                is_limited: input.plan.get_type(candidate.index).is_limited,
                price: item.price.into_value(),
                cpu: candidate.alone.taken.cpu,
                powergrid: candidate.alone.taken.powergrid,
                grades,
                kind,
            }
        })
        .collect_vec();
    let get_highest = |get_use: fn(&SearchItem) -> Value| list.iter().map(get_use).fold(Value::ZERO, Value::max);
    Some(SearchItems {
        attr_count: stand_ins.attrs.iter().filter(|attr| !attr.is_set_bonus()).count(),
        highest_cpu: get_highest(|item| item.cpu),
        highest_powergrid: get_highest(|item| item.powergrid),
        attrs: stand_ins.attrs.clone(),
        values,
        list,
        kinds,
        spaces: Mutex::new(Vec::new()),
    })
}

// Get different values of an attribute, from the neutral one to the best one. Returns nothing if
// some values are worse than the neutral one
fn get_attr_values(attr: &StandInAttr, candidate_values: impl Iterator<Item = Value>) -> Option<Vec<Value>> {
    let neutral = attr.neutral;
    let mut values = candidate_values
        .chain(std::iter::once(neutral))
        .sorted()
        .dedup()
        .collect_vec();
    if values[0] != neutral {
        values.reverse();
    }
    // At least two values are needed to find how they are combined, so there is one more
    if !attr.is_set_bonus() {
        values.insert(1, (neutral + values[1]) / Value::TWO);
    }
    (values[0] == neutral).then_some(values)
}
