use super::{
    candidate_mutated::OptDmgCandidateMutated, candidate_unlimited::OptDmgCandidateUnlimited, error::OptDmgError,
    result::OptDmgResult, stat_options::OptDmgStatOptions,
};
use crate::{Fit, PValue};

impl<'sol> Fit<'sol> {
    /// Finds the combination of rigs and low slot modules for the free slots which maximizes the
    /// stat within budget, and can be fitted.
    pub fn opt_dmg(
        &mut self,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        stat_options: &OptDmgStatOptions,
    ) -> Result<OptDmgResult, OptDmgError> {
        let plan = self.plan_opt_dmg(candidates_unlimited, candidates_mutated, budget, stat_options)?;
        let search = plan.make_search();
        self.run_opt_dmg(&search);
        search.into_result()
    }
}
