use crate::{
    RemoveMode, Rig,
    api::item::shared::remove_from_ordered,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Rig<'sol> {
    pub fn remove(self, pos_mode: RemoveMode) {
        self.sol.internal_remove_rig(self.uid, pos_mode)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_remove_rig(&mut self, rig_uid: UItemId, pos_mode: RemoveMode) {
        SolCore::util_remove_rig(&mut self.u_data, &mut self.svc, rig_uid, &mut self.reuse.eupdates);
        let u_rig = self.u_data.items.get(rig_uid).dc_rig().unwrap();
        let pos = u_rig.get_pos();
        let u_fit_rack = &mut self.u_data.fits.get_mut(u_rig.get_fit_uid()).rigs;
        remove_from_ordered(u_fit_rack, &mut self.u_data.items, pos, pos_mode);
        self.internal_discard_item(rig_uid, |rig_uid| UndoStep::RigRemoved(rig_uid, pos_mode));
    }
}
