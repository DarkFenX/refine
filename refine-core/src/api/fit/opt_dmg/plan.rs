use std::sync::Arc;

use super::{
    measure::{OptDmgCandidate, OptDmgRole, OptDmgType},
    run::OptDmgSearch,
    search::SearchCandidates,
    support::{OptDmgSet, OptDmgStat, OptDmgValidation},
};
use crate::{PValue, stats::StatRounding};

// Relative difference which can come from the order of calculations
const PRICE_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-12);

/// Everything about candidates which is needed to find the best combination of them.
///
/// A plan made on a solar system can be run on its clones, e.g. one per thread.
pub struct OptDmgPlan {
    pub(super) stat: OptDmgStat,
    pub(super) fitting_rounding: StatRounding,
    pub(super) validation: OptDmgValidation,
    pub(super) budget: PValue,
    // Everything else refers to candidates by their positions here
    pub(super) candidates: Vec<OptDmgCandidate>,
    pub(super) types: Vec<OptDmgType>,
    // Measured without any fixed items
    pub(super) free: Arc<SearchCandidates>,
    // The most promising ones go first
    pub(super) sets: Vec<OptDmgSet>,
    pub(super) slot_count: usize,
}

impl OptDmgPlan {
    /// Starts a search. Any count of solar systems can take part in it.
    pub fn make_search(&self) -> OptDmgSearch<'_> {
        OptDmgSearch::new(self)
    }
    /// Checks if there is so little to try, that several solar systems are of no use.
    pub fn is_small(&self) -> bool {
        const SMALL_COMBINATION_COUNT: usize = 1000;
        // Every slot has one of candidates, or nothing
        let combination_count = (1..=self.slot_count).try_fold(self.sets.len(), |count, slot| {
            Some(count.checked_mul(self.free.list.len() + slot)? / slot)
        });
        combination_count.is_some_and(|count| count <= SMALL_COMBINATION_COUNT)
    }
    pub(super) fn get_type(&self, index: usize) -> &OptDmgType {
        &self.types[self.candidates[index].type_index]
    }
    pub(super) fn iter_indexes(&self, role: OptDmgRole) -> impl Iterator<Item = usize> {
        (0..self.candidates.len()).filter(move |&index| self.get_type(index).role == role)
    }
    /// Checks if a candidate changes another one.
    pub(super) fn is_changing(&self, index: usize, other_index: usize) -> bool {
        let other_type_index = self.candidates[other_index].type_index;
        self.get_type(index).changed_types.contains(&other_type_index)
    }
    /// Checks if what modules of a type do can depend on a candidate, or the other way around.
    pub(super) fn is_related(&self, index: usize, module_type_index: usize) -> bool {
        let candidate = &self.candidates[index];
        let module_type = &self.types[module_type_index];
        self.get_type(index).changed_types.contains(&module_type_index)
            || module_type.changed_types.contains(&candidate.type_index)
            || module_type.needs_rigs && candidate.item.is_rig
    }
    /// Prices are summed up in different order than for the result, so it lets a bit more through.
    pub(super) fn is_within_budget(&self, price: PValue) -> bool {
        price <= self.budget * (PValue::ONE + PRICE_TOLERANCE)
    }
    pub(super) fn get_price(&self, indexes: &[usize]) -> PValue {
        (indexes.iter()).fold(PValue::ZERO, |price, &index| price + self.candidates[index].item.price)
    }
}
