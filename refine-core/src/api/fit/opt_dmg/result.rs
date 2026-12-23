use super::plan::OptDmgPlan;
use crate::{ItemTypeId, PValue};

/// Best combination found.
#[derive(Clone)]
pub struct OptDmgResult {
    pub unlimited_type_ids: Vec<ItemTypeId>,
    /// Mutated modules, as indexes in the list of mutated candidates passed by the caller.
    pub mutated_indexes: Vec<usize>,
    pub price: PValue,
    pub dps: PValue,
    // Values of slots in the plan, pick one of equal results
    combination: Vec<u16>,
}
impl OptDmgResult {
    pub(super) fn new(plan: &OptDmgPlan, combination: &[u16], price: PValue, dps: PValue) -> Self {
        Self {
            unlimited_type_ids: plan
                .iter_combination_candidates(combination)
                .filter(|candidate| candidate.mutation.is_none())
                .map(|candidate| ItemTypeId::from_aid(candidate.type_aid))
                .collect(),
            mutated_indexes: plan
                .iter_combination_candidates(combination)
                .filter_map(|candidate| candidate.mutation.as_ref().map(|mutation| mutation.input_index))
                .collect(),
            price,
            dps,
            combination: combination.to_vec(),
        }
    }
    /// Result with nothing in the slots.
    pub(super) fn new_empty(plan: &OptDmgPlan, dps: PValue) -> Self {
        Self::new(plan, &vec![0; plan.slot_count], PValue::ZERO, dps)
    }
    pub fn is_better_than(&self, other: &Self) -> bool {
        match self.dps.cmp(&other.dps) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => match self.price.cmp(&other.price) {
                std::cmp::Ordering::Less => true,
                std::cmp::Ordering::Greater => false,
                std::cmp::Ordering::Equal => self.combination < other.combination,
            },
        }
    }
}
