use crate::{
    AddMode, Fit, ItemTypeId, RemoveMode, Service, ServiceState,
    ad::AItemId,
    api::item::shared::{add_to_ordered, get_ordered_add_pos, get_ordered_add_undo_mode, return_to_ordered},
    err::basic::ServicePosLimitError,
    sol::{SolCore, UndoStep},
    ud::{UFitId, UItem, UItemId, UService},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn add_service(
        &mut self,
        pos_mode: AddMode,
        type_id: ItemTypeId,
        state: ServiceState,
    ) -> Result<Service<'_>, ServiceAddError> {
        let service_uid = self
            .sol
            .internal_add_service(self.uid, pos_mode, type_id.into_aid(), state)?;
        Ok(Service::new(self.sol, service_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceAddError {
    #[error(transparent)]
    ServicePosLimit(#[from] ServicePosLimitError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_service(
        &mut self,
        fit_uid: UFitId,
        pos_mode: AddMode,
        type_aid: AItemId,
        state: ServiceState,
    ) -> Result<UItemId, ServicePosLimitError> {
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).services;
        // Calculate position for the service before changing anything, since the service or
        // services it shifts might need a position past the last one
        let Some(pos) = get_ordered_add_pos(u_fit_rack, pos_mode) else {
            return Err(ServicePosLimitError {
                fit_id: self.u_data.fits.get_ext_id_by_int_id(fit_uid),
            });
        };
        let item_id = self.u_data.items.alloc_id();
        let u_service = UService::new(item_id, type_aid, fit_uid, state, pos, self.u_data.src.get_rd());
        let u_item = UItem::Service(u_service);
        let service_uid = self.u_data.items.add(u_item);
        // Check if there is a service on position we want to have service, and if yes, remove it
        // before adding new one
        if let AddMode::Replace(..) = pos_mode
            && let Some(old_service_uid) = u_fit_rack.get(pos)
        {
            self.internal_remove_service(old_service_uid, RemoveMode::Free);
        }
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).services;
        add_to_ordered(u_fit_rack, &mut self.u_data.items, service_uid, pos, pos_mode);
        SolCore::util_add_service(&mut self.u_data, &mut self.svc, service_uid, &mut self.reuse.eupdates);
        if self.undo.is_recording() {
            self.undo
                .record(UndoStep::ServiceAdded(service_uid, get_ordered_add_undo_mode(pos_mode)));
        }
        Ok(service_uid)
    }
    pub(in crate::api) fn internal_reattach_service(&mut self, service_uid: UItemId, pos_mode: RemoveMode) {
        self.u_data.items.reattach(service_uid);
        let u_service = self.u_data.items.get(service_uid).dc_service().unwrap();
        let fit_uid = u_service.get_fit_uid();
        let pos = u_service.get_pos();
        // Put service back to the position it was removed from
        let u_fit_rack = &mut self.u_data.fits.get_mut(fit_uid).services;
        return_to_ordered(u_fit_rack, &mut self.u_data.items, service_uid, pos, pos_mode);
        SolCore::util_add_service(&mut self.u_data, &mut self.svc, service_uid, &mut self.reuse.eupdates);
    }
}
