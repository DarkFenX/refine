use crate::{
    ItemTypeId, Service,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Service<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_service_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_service_type_aid(&mut self, service_uid: UItemId, type_aid: AItemId) {
        let u_item = self.u_data.items.get(service_uid);
        let old_type_aid = u_item.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        SolCore::util_remove_service(&mut self.u_data, &mut self.svc, service_uid, &mut self.reuse.eupdates);
        let u_service = self.u_data.items.get_mut(service_uid).dc_service_mut().unwrap();
        u_service.set_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ServiceType(service_uid, old_type_aid));
        }
        SolCore::util_add_service(&mut self.u_data, &mut self.svc, service_uid, &mut self.reuse.eupdates);
    }
}
