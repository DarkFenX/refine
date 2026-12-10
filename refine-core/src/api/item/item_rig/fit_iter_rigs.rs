use crate::{EntityIter, Fit, Rig};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Iterates over rigs, ordered by position.
    pub fn iter_rigs(&mut self) -> EntityIter<'_, Rig<'_>> {
        let rig_uids = self.sol.u_data.fits.get(self.uid).rigs.iter_uids().collect();
        EntityIter::new(self.sol, rig_uids)
    }
}
