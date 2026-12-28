use crate::{
    Fighter,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fighter<'sol> {
    pub fn remove(self) {
        self.sol.internal_remove_fighter(self.uid);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_remove_fighter(&mut self, fighter_uid: UItemId) {
        // Remove incoming projections
        self.internal_remove_incoming_projections(fighter_uid);
        let autocharge_uids = SolCore::util_detach_item_autocharges(
            &mut self.u_data,
            &mut self.svc,
            fighter_uid,
            &mut self.reuse.eupdates,
        );
        // Update services
        SolCore::util_remove_fighter(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        // Update user data
        let u_fighter = self.u_data.items.get(fighter_uid).dc_fighter().unwrap();
        let u_fit = self.u_data.fits.get_mut(u_fighter.get_fit_uid());
        u_fit.fighters.remove(&fighter_uid);
        match self.undo.is_recording() {
            true => {
                for &autocharge_uid in autocharge_uids.iter() {
                    self.u_data.items.detach(autocharge_uid);
                }
                self.u_data.items.detach(fighter_uid);
                self.undo
                    .record_autocharges(UndoStep::FighterRemoved(fighter_uid), autocharge_uids);
            }
            false => {
                for autocharge_uid in autocharge_uids.into_iter() {
                    self.u_data.items.remove(autocharge_uid);
                }
                self.u_data.items.remove(fighter_uid);
            }
        }
    }
}
