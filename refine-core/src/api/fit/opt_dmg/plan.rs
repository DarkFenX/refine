use super::support::{OptDmgPlanCandidate, SlotCombination, SlotCombinationCounts};
use crate::{
    ItemTypeId, PValue,
    stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions},
    svc::vast::ValOptionsInt,
    ud::UItemId,
};

/// Candidates left after prefiltering, and everything needed to evaluate their combinations.
///
/// A plan made on a solar system can be run on its clones, e.g. one per thread.
pub struct OptDmgPlan {
    pub(super) slot_count: usize,
    pub(super) budget: PValue,
    pub(super) item_kinds: StatDmgItemKinds,
    pub(super) time_options: StatTimeOptions,
    pub(super) crit_options: StatCritOptions,
    pub(super) projectee_uid: Option<UItemId>,
    pub(super) val_options: ValOptionsInt,
    // Unlimited candidates first, then mutated ones grouped by mutated type
    pub(super) candidates: Vec<OptDmgPlanCandidate>,
    pub(super) combination_counts: SlotCombinationCounts,
}
impl OptDmgPlan {
    pub fn get_combination_count(&self) -> u64 {
        self.combination_counts.total()
    }
    /// Types of unlimited candidates left after prefiltering.
    pub fn iter_candidate_unlimited_type_ids(&self) -> impl Iterator<Item = ItemTypeId> {
        self.candidates
            .iter()
            .filter(|candidate| candidate.mutation.is_none())
            .map(|candidate| ItemTypeId::from_aid(candidate.type_aid))
    }
    /// Indexes of mutated candidates left after prefiltering, in the list passed by the caller.
    pub fn iter_candidate_mutated_indexes(&self) -> impl Iterator<Item = usize> {
        self.candidates
            .iter()
            .filter_map(|candidate| candidate.mutation.as_ref().map(|mutation| mutation.input_index))
    }
    pub(super) fn first_combination(&self, index: u64) -> SlotCombination {
        SlotCombination::from_index(&self.combination_counts, index)
    }
}
