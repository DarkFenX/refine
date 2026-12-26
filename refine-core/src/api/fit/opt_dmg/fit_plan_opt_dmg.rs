use std::sync::Arc;

use super::{
    candidate_mutated::OptDmgCandidateMutated,
    candidate_unlimited::OptDmgCandidateUnlimited,
    error::OptDmgError,
    measure::OptDmgRole,
    plan::OptDmgPlan,
    search::{SearchCandidate, SearchCandidates},
    stat_options::OptDmgStatOptions,
    support::OptDmgStat,
};
use crate::{Fit, PValue, sol::SolCore, stats::StatRounding, ud::UFitId};

// Different values of attributes are counted with 16-bit numbers by the search
const MAX_CANDIDATES: usize = 65_000;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Finds out what candidates do, and how to go through their combinations.
    pub fn plan_opt_dmg(
        &mut self,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        fitting_rounding: StatRounding,
        stat_options: &OptDmgStatOptions,
    ) -> Result<OptDmgPlan, OptDmgError> {
        self.sol.internal_plan_opt_dmg(
            self.uid,
            candidates_unlimited,
            candidates_mutated,
            budget,
            fitting_rounding,
            stat_options,
        )
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn internal_plan_opt_dmg(
        &mut self,
        fit_uid: UFitId,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        fitting_rounding: StatRounding,
        stat_options: &OptDmgStatOptions,
    ) -> Result<OptDmgPlan, OptDmgError> {
        let stat = OptDmgStat::new(stat_options);
        let validation = self.make_opt_dmg_validation(fit_uid, fitting_rounding);
        self.internal_with_unrecorded_changes(|sol| {
            let base = sol.get_opt_dmg_base(fit_uid, &stat, fitting_rounding);
            let inputs = sol.measure_opt_dmg_inputs(
                fit_uid,
                &stat,
                fitting_rounding,
                &validation,
                &base,
                budget,
                candidates_unlimited,
                candidates_mutated,
            );
            if inputs.candidates.len() > MAX_CANDIDATES {
                return Err(OptDmgError::TooManyCombinations);
            }
            let types = sol.find_opt_dmg_types(fit_uid, &stat, &inputs)?;
            let free = (inputs.candidates.iter().enumerate())
                .filter(|(_, candidate)| {
                    let candidate_type = &types[candidate.type_index];
                    candidate_type.role == OptDmgRole::Free
                        && candidate.is_within_count_limits
                        && (candidate_type.needs_others || candidate.alone.raises_damage(&base))
                })
                .map(|(index, candidate)| SearchCandidate {
                    index,
                    alone: candidate.alone.clone(),
                })
                .collect();
            let mut plan = OptDmgPlan {
                stat,
                fitting_rounding,
                validation,
                budget,
                candidates: inputs.candidates,
                types,
                free: Arc::new(SearchCandidates::new(free)),
                // Filled later
                sets: Vec::new(),
                slot_count: sol.get_opt_dmg_slot_count(fit_uid),
            };
            plan.sets = sol.list_opt_dmg_sets(fit_uid, &plan)?;
            Ok(plan)
        })
    }
}
