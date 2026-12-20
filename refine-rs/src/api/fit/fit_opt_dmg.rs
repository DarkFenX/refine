use crate::{
    Fit,
    err::core::OptDmgPlanError,
    opt::{FitOptDmgCmd, FitOptDmgResp},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Fit<'_, '_> {
    /// Finds damage modules for the free low slots which maximize DPS within the budget and pass
    /// validation. Runs on the heavy threadpool, using all its threads.
    #[tracing::instrument(name = "fit-opt-dmg", level = "error", skip_all)]
    pub async fn opt_dmg(&mut self, opt_cmd: FitOptDmgCmd) -> Result<FitOptDmgResp, OptDmgPlanError> {
        // Variables for move
        let fit_id = self.id;
        self.sol
            .exec_heavy_infallible(move |core_sol| opt_cmd.execute(core_sol, fit_id))
            .await
    }
}
