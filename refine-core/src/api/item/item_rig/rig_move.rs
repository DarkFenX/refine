use crate::{
    MoveMode, Rig,
    api::item::shared::move_within_ordered,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Rig<'sol> {
    pub fn move_(&mut self, pos_mode: MoveMode) {
        self.sol.internal_move_rig(self.uid, pos_mode)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_move_rig(&mut self, rig_uid: UItemId, pos_mode: MoveMode) {
        let u_rig = self.u_data.items.get(rig_uid).dc_rig().unwrap();
        let u_fit_rack = &mut self.u_data.fits.get_mut(u_rig.get_fit_uid()).rigs;
        let Some(undo_pos_mode) = move_within_ordered(u_fit_rack, &mut self.u_data.items, rig_uid, pos_mode) else {
            return;
        };
        if self.undo.is_recording() {
            self.undo.record(UndoStep::RigMoved(rig_uid, undo_pos_mode));
        }
    }
}
