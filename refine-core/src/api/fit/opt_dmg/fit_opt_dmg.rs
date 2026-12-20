use super::{
    candidate::OptDmgCandidate, fit_plan_opt_dmg::OptDmgPlanError, options::OptDmgOptions, result::OptDmgResult,
};
use crate::{Fit, val::ValOptions};

impl<'sol> Fit<'sol> {
    /// Finds the combination of candidates for the free slots which maximizes the stat within
    /// budget and passes validation.
    pub fn opt_dmg(
        &mut self,
        candidates: &[OptDmgCandidate],
        options: &OptDmgOptions,
        val_options: &ValOptions,
    ) -> Result<OptDmgResult, OptDmgPlanError> {
        let plan = self.plan_opt_dmg(candidates, options, val_options)?;
        let count = plan.get_combination_count();
        // The plan checked that the fit passes validation, and the first combination leaves the
        // free slots empty, so the run always finds a valid combination
        self.run_opt_dmg(&plan, 0..count)
            .map_err(|_| OptDmgPlanError::FitFailsValidation)
    }
}
