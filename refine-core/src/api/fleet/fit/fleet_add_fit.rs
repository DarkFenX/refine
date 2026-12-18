use crate::{FitId, Fleet, FleetId, err::basic::FitFoundError};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fleet<'sol> {
    /// Add fit, moving it out of its current fleet.
    pub fn add_fit(&mut self, fit_id: &FitId) -> Result<(), FleetFitAddError> {
        let fit_uid = self.sol.u_data.fits.get_int_id_by_ext_id_err(fit_id)?;
        let u_fit = self.sol.u_data.fits.get(fit_uid);
        if u_fit.fleet == Some(self.uid) {
            return Err(FleetFitAddError::FitAlreadyInThisFleet(
                self.sol.u_data.fleets.get_ext_id_by_int_id(self.uid),
                *fit_id,
            ));
        }
        self.sol.internal_set_fit_fleet(fit_uid, Some(self.uid));
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FleetFitAddError {
    #[error(transparent)]
    FitNotFound(#[from] FitFoundError),
    #[error("fit {1} is already a member of fleet {0}")]
    FitAlreadyInThisFleet(FleetId, FitId),
}
