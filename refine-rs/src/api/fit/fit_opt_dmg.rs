use crate::{
    Fit,
    err::core::OptDmgError,
    opt::{FitOptDmgCmd, FitOptDmgResp},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Fit<'_, '_> {
    /// Finds rigs and low slot modules for the free slots which maximize DPS within the budget, and
    /// can be fitted together. Runs on the heavy threadpool, using all its threads unless the
    /// command limits them.
    #[tracing::instrument(name = "fit-opt-dmg", level = "error", skip_all)]
    pub async fn opt_dmg(&mut self, opt_cmd: FitOptDmgCmd) -> Result<FitOptDmgResp, OptDmgError> {
        // Variables for move
        let fit_id = self.id;
        self.sol
            .exec_heavy_infallible(move |core_sol| opt_cmd.execute(core_sol, fit_id))
            .await
    }
}
