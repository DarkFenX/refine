use super::shared::get_fit_rack_mut;
use crate::{
    Module, MoveMode,
    api::item::shared::move_within_ordered,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    pub fn move_(&mut self, pos_mode: MoveMode) {
        self.sol.internal_move_module(self.uid, pos_mode)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_move_module(&mut self, module_uid: UItemId, pos_mode: MoveMode) {
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        let u_fit_rack = get_fit_rack_mut(&mut self.u_data.fits, u_module.get_fit_uid(), u_module.get_rack());
        let Some(undo_pos_mode) = move_within_ordered(u_fit_rack, &mut self.u_data.items, module_uid, pos_mode) else {
            return;
        };
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ModuleMoved(module_uid, undo_pos_mode));
        }
    }
}
