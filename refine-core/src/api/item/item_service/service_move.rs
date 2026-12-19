use crate::{
    MoveMode, Service,
    api::item::shared::move_within_ordered,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Service<'sol> {
    pub fn move_(&mut self, pos_mode: MoveMode) {
        self.sol.internal_move_service(self.uid, pos_mode)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_move_service(&mut self, service_uid: UItemId, pos_mode: MoveMode) {
        let u_service = self.u_data.items.get(service_uid).dc_service().unwrap();
        let u_fit_rack = &mut self.u_data.fits.get_mut(u_service.get_fit_uid()).services;
        let Some(undo_pos_mode) = move_within_ordered(u_fit_rack, &mut self.u_data.items, service_uid, pos_mode) else {
            return;
        };
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ServiceMoved(service_uid, undo_pos_mode));
        }
    }
}
