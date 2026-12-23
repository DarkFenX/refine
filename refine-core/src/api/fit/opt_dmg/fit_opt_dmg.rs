use super::{
    candidate_mutated::OptDmgCandidateMutated, candidate_unlimited::OptDmgCandidateUnlimited,
    fit_plan_opt_dmg::OptDmgPlanError, result::OptDmgResult, stat_options::OptDmgStatOptions,
};
use crate::{Count, Fit, PValue, val::ValOptions};

impl<'sol> Fit<'sol> {
    /// Finds the combination of candidates for the free slots which maximizes the stat within
    /// budget and passes validation.
    pub fn opt_dmg(
        &mut self,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        slot_limit: Option<Count>,
        stat_options: &OptDmgStatOptions,
        val_options: &ValOptions,
    ) -> Result<OptDmgResult, OptDmgPlanError> {
        let plan = self.plan_opt_dmg(
            candidates_unlimited,
            candidates_mutated,
            budget,
            slot_limit,
            stat_options,
            val_options,
        )?;
        if let Some(search) = plan.make_search() {
            return Ok(search.run(|search| self.run_opt_dmg_search(search)));
        }
        let count = plan
            .get_combination_count()
            .ok_or(OptDmgPlanError::TooManyCombinations)?;
        // The plan checked that the fit passes validation, and the first combination leaves the
        // free slots empty, so the run always finds a valid combination
        self.run_opt_dmg(&plan, 0..count)
            .map_err(|_| OptDmgPlanError::FitFailsValidation)
    }
}
