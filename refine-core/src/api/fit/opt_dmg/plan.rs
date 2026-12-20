use super::support::{OptDmgPlanCandidate, SlotCombination};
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
    pub(super) candidates: Vec<OptDmgPlanCandidate>,
    pub(super) combination_count: u64,
}
impl OptDmgPlan {
    pub fn get_combination_count(&self) -> u64 {
        self.combination_count
    }
    pub fn iter_candidate_type_ids(&self) -> impl ExactSizeIterator<Item = ItemTypeId> {
        self.candidates
            .iter()
            .map(|candidate| ItemTypeId::from_aid(candidate.type_aid))
    }
    pub(super) fn first_combination(&self, index: u64) -> SlotCombination {
        SlotCombination::from_index(self.candidates.len(), self.slot_count, index)
    }
}
