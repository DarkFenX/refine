use crate::{
    ItemId, Module, RangedProj,
    api::get_ship_rib,
    err::{
        ProjAddError,
        basic::{ItemReceiveProjError, ProjNotFoundError},
    },
    sol::{SolCore, UndoStep},
    ud::{UItemId, UProjData},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    pub fn add_proj(&mut self, projectee_item_id: &ItemId) -> Result<RangedProj<'_>, ProjAddError> {
        let projectee_uid = self
            .sol
            .u_data
            .items
            .get_projectee_uid_by_id::<ProjAddError>(projectee_item_id)?;
        self.sol.internal_add_module_proj(self.uid, projectee_uid)?;
        Ok(RangedProj::new(self.sol, self.uid, projectee_uid))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_module_proj(
        &mut self,
        module_uid: UItemId,
        projectee_uid: UItemId,
    ) -> Result<(), ProjAddError> {
        // Check projector
        let u_item = self.u_data.items.get(module_uid);
        let u_module = u_item.dc_module().unwrap();
        // Check if projection has already been defined
        let projectee_u_item = self.u_data.items.get(projectee_uid);
        if u_module.get_projs().contains(projectee_uid) {
            return Err(ProjNotFoundError {
                projector_item_id: u_module.get_item_id(),
                projectee_item_id: projectee_u_item.get_item_id(),
            }
            .into());
        }
        // Check if projectee can receive projections by getting its user physics
        let Some(&projectee_physics) = projectee_u_item.get_direct_physics() else {
            return Err(ItemReceiveProjError {
                item_id: projectee_u_item.get_item_id(),
                item_kind: projectee_u_item.get_item_kind(),
            }
            .into());
        };
        let ship_physics = self.u_data.get_fit_ship_physics(u_module.get_fit_uid());
        let u_proj_data = Some(UProjData::from_physics_with_rib(
            ship_physics,
            projectee_physics,
            get_ship_rib(&self.u_data, u_module.get_fit_uid()),
            projectee_u_item.get_r_item_base(),
        ));
        let charge_uid = u_module.get_charge_uid();
        // Update user data for module
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        u_module.get_projs_mut().add(projectee_uid, u_proj_data);
        self.rev_projs.reg_projectee(module_uid, projectee_uid);
        // Update user data for charge
        if let Some(charge_uid) = charge_uid {
            let u_charge = self.u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
            u_charge.get_projs_mut().add(projectee_uid, u_proj_data);
            self.rev_projs.reg_projectee(charge_uid, projectee_uid);
        }
        // Update services for module
        SolCore::util_add_item_projection(&self.u_data, &mut self.svc, module_uid, projectee_uid, u_proj_data);
        // Update services for charge
        if let Some(charge_uid) = charge_uid {
            SolCore::util_add_item_projection(&self.u_data, &mut self.svc, charge_uid, projectee_uid, u_proj_data);
        }
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ProjAdded(module_uid, projectee_uid));
        }
        Ok(())
    }
}
