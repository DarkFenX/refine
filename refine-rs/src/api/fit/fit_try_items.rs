use crate::{
    Fit,
    trial::{FitTryItemsCmd, FitTryItemsResp},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Fit<'_, '_> {
    #[tracing::instrument(name = "fit-try", level = "error", skip_all)]
    pub async fn try_items(&mut self, try_cmd: FitTryItemsCmd) -> FitTryItemsResp {
        // Variables for move
        let fit_id = self.id;
        self.sol
            .exec_standard_infallible(move |core_sol| {
                // Holding mutex on sol - nothing can remove the core fit without consuming the
                // high-level Fit
                let mut core_fit = core_sol.get_fit(&fit_id).unwrap();
                try_cmd.execute(&mut core_fit)
            })
            .await
    }
}
