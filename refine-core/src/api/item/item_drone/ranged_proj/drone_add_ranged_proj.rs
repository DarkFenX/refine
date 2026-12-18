use crate::{
    Drone, ItemId, RangedProj,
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
impl<'sol> Drone<'sol> {
    pub fn add_proj(&mut self, projectee_item_id: &ItemId) -> Result<RangedProj<'_>, ProjAddError> {
        let projectee_uid = self
            .sol
            .u_data
            .items
            .get_projectee_uid_by_id::<ProjAddError>(projectee_item_id)?;
        self.sol.internal_add_drone_proj(self.uid, projectee_uid)?;
        Ok(RangedProj::new(self.sol, self.uid, projectee_uid))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_drone_proj(
        &mut self,
        drone_uid: UItemId,
        projectee_uid: UItemId,
    ) -> Result<(), ProjAddError> {
        // Check projector
        let u_drone = self.u_data.items.get(drone_uid).dc_drone().unwrap();
        // Check if projection has already been defined
        let projectee_u_item = self.u_data.items.get(projectee_uid);
        if u_drone.get_projs().contains(projectee_uid) {
            return Err(ProjNotFoundError {
                projector_item_id: u_drone.get_item_id(),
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
        let drone_physics = *u_drone.get_physics();
        let u_proj_data = Some(UProjData::from_physics_with_rib(
            drone_physics,
            projectee_physics,
            u_drone.get_r_item_base(),
            projectee_u_item.get_r_item_base(),
        ));
        // Update user data
        let u_drone = self.u_data.items.get_mut(drone_uid).dc_drone_mut().unwrap();
        u_drone.get_projs_mut().add(projectee_uid, u_proj_data);
        self.rev_projs.reg_projectee(drone_uid, projectee_uid);
        // Update services
        SolCore::util_add_item_projection(&self.u_data, &mut self.svc, drone_uid, projectee_uid, u_proj_data);
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ProjAdded(drone_uid, projectee_uid));
        }
        Ok(())
    }
}
