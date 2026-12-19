use crate::{
    RemoveMode, Service,
    api::item::shared::remove_from_ordered,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Service<'sol> {
    pub fn remove(self, pos_mode: RemoveMode) {
        self.sol.internal_remove_service(self.uid, pos_mode)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_remove_service(&mut self, service_uid: UItemId, pos_mode: RemoveMode) {
        SolCore::util_remove_service(&mut self.u_data, &mut self.svc, service_uid, &mut self.reuse.eupdates);
        let u_service = self.u_data.items.get(service_uid).dc_service().unwrap();
        let pos = u_service.get_pos();
        let u_fit_rack = &mut self.u_data.fits.get_mut(u_service.get_fit_uid()).services;
        remove_from_ordered(u_fit_rack, &mut self.u_data.items, pos, pos_mode);
        self.internal_discard_item(service_uid, |service_uid| {
            UndoStep::ServiceRemoved(service_uid, pos_mode)
        });
    }
}
