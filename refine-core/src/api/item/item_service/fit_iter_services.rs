use crate::{EntityIter, Fit, Service};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Iterates over services, ordered by position.
    pub fn iter_services(&mut self) -> EntityIter<'_, Service<'_>> {
        let service_uids = self.sol.u_data.fits.get(self.uid).services.iter_uids().collect();
        EntityIter::new(self.sol, service_uids)
    }
}
