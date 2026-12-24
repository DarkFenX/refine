use std::cmp::Ordering;

use itertools::Itertools;

use super::{plan::OptDmgPlan, support::OptDmgItem};
use crate::{ItemTypeId, PValue};

// The same set has a bit different damage when its items are fitted in a different order
const DPS_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-12);

/// Best combination found.
#[derive(Clone)]
pub struct OptDmgResult {
    /// Types of unlimited candidates, both rigs and modules.
    pub unlimited_type_ids: Vec<ItemTypeId>,
    /// Mutated modules, as indexes in the list of mutated candidates passed by the caller.
    pub mutated_indexes: Vec<usize>,
    pub price: PValue,
    pub dps: PValue,
    // Indexes in the list of unlimited candidates, pick one of equal results
    unlimited_indexes: Vec<usize>,
}
impl OptDmgResult {
    /// Takes positions of candidates in the plan.
    pub(super) fn new(plan: &OptDmgPlan, indexes: impl Iterator<Item = usize>, dps: PValue) -> Self {
        // Unlimited candidates go first there, and both kinds are in the order they were passed in
        let items = indexes.sorted().map(|index| &plan.candidates[index].item).collect_vec();
        let (unlimited, mutated): (Vec<&OptDmgItem>, Vec<&OptDmgItem>) =
            items.iter().copied().partition(|item| item.is_unlimited());
        Self {
            unlimited_type_ids: (unlimited.iter())
                .map(|item| ItemTypeId::from_aid(item.type_aid))
                .collect(),
            mutated_indexes: mutated.iter().map(|item| item.input_index).collect(),
            price: items.iter().fold(PValue::ZERO, |price, item| price + item.price),
            dps,
            unlimited_indexes: unlimited.iter().map(|item| item.input_index).collect(),
        }
    }
    /// Between results with the same damage, the cheaper one is better.
    pub(super) fn is_better_than(&self, other: &Self) -> bool {
        if (self.dps - other.dps).abs() > other.dps * DPS_TOLERANCE {
            return self.dps > other.dps;
        }
        let get_indexes = |result: &Self| (result.unlimited_indexes.clone(), result.mutated_indexes.clone());
        match self.price.cmp(&other.price) {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => get_indexes(self) < get_indexes(other),
        }
    }
}
