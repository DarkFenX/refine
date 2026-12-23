use super::{
    search::{OptDmgSearch, SearchBasis},
    support::{OptDmgPlanCandidate, SlotCombination, SlotCombinationCounts},
};
use crate::{
    ItemTypeId, PValue,
    stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions, StatTimeOptionsBurst},
    svc::vast::ValOptionsInt,
};

/// Candidates left after prefiltering, and everything needed to evaluate their combinations.
///
/// A plan made on a solar system can be run on its clones, e.g. one per thread.
pub struct OptDmgPlan {
    pub(super) slot_count: usize,
    pub(super) budget: PValue,
    pub(super) item_kinds: StatDmgItemKinds,
    pub(super) time_options: StatTimeOptions,
    // Over limited time, weapons make a whole number of shots, and small improvements can change
    // nothing on their own. Over unlimited time, reloads make faster weapons worth less. Burst
    // damage has neither, and what improves it improves damage over time as well
    pub(super) smooth_time_options: StatTimeOptions,
    pub(super) crit_options: StatCritOptions,
    pub(super) val_options: ValOptionsInt,
    // Unlimited candidates first, then mutated ones grouped by mutated type
    pub(super) candidates: Vec<OptDmgPlanCandidate>,
    // Not there if the total count does not fit
    pub(super) combination_counts: Option<SlotCombinationCounts>,
    // Not there if candidates do not fit assumptions of the search
    pub(super) search_basis: Option<SearchBasis>,
}
impl OptDmgPlan {
    /// Checks if damage is over some time, limited or not.
    pub(super) fn is_over_time(&self) -> bool {
        matches!(&self.time_options, StatTimeOptions::Sim(_))
    }
    /// Returns nothing if there are too many combinations to count.
    pub fn get_combination_count(&self) -> Option<u64> {
        self.combination_counts.as_ref().map(|counts| counts.total())
    }
    /// Makes a search, which finds the best combination without trying all of them.
    ///
    /// Returns nothing if candidates are not suitable for that. Combinations can always be counted
    /// in this case.
    pub fn make_search(&self) -> Option<OptDmgSearch<'_>> {
        self.search_basis.as_ref().map(|basis| OptDmgSearch::new(self, basis))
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
    pub(super) fn first_combination(&self, index: u64) -> Option<SlotCombination> {
        self.combination_counts
            .as_ref()
            .map(|counts| SlotCombination::from_index(counts, index))
    }
    pub(super) fn iter_combination_candidates(&self, values: &[u16]) -> impl Iterator<Item = &OptDmgPlanCandidate> {
        values
            .iter()
            .filter(|&&value| value > 0)
            .map(|&value| &self.candidates[usize::from(value - 1)])
    }
    pub(super) fn get_combination_price(&self, values: &[u16]) -> PValue {
        self.iter_combination_candidates(values)
            .fold(PValue::ZERO, |price, candidate| price + candidate.price)
    }
}

pub(super) fn make_smooth_time_options(time_options: StatTimeOptions) -> StatTimeOptions {
    match time_options {
        StatTimeOptions::Sim(_) => StatTimeOptions::Burst(StatTimeOptionsBurst { .. }),
        StatTimeOptions::Burst(_) => time_options,
    }
}
