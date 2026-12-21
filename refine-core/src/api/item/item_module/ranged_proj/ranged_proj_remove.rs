use crate::{
    err::basic::ProjFoundError,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

impl SolCore {
    pub(in crate::api::item) fn internal_remove_module_proj(
        &mut self,
        module_uid: UItemId,
        projectee_uid: UItemId,
    ) -> Result<(), ProjFoundError> {
        // Check if projection is defined
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        if !u_module.get_projs().contains(projectee_uid) {
            return Err(ProjFoundError {
                projector_item_id: u_module.get_item_id(),
                projectee_item_id: self.u_data.items.get_id_by_uid(projectee_uid),
            });
        };
        let charge_uid = u_module.get_charge_uid();
        // Update services for charge
        if let Some(charge_uid) = charge_uid {
            SolCore::util_remove_item_projection(&self.u_data, &mut self.svc, charge_uid, projectee_uid);
        }
        // Update services for module
        SolCore::util_remove_item_projection(&self.u_data, &mut self.svc, module_uid, projectee_uid);
        // Update user data for charge
        if let Some(charge_uid) = charge_uid {
            self.u_data.items.remove_proj(charge_uid, projectee_uid);
        }
        // Update user data for module
        self.u_data.items.remove_proj(module_uid, projectee_uid);
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ProjRemoved(module_uid, projectee_uid));
        }
        Ok(())
    }
}
