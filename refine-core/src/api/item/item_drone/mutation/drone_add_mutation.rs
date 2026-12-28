use crate::{
    Drone, ItemTypeId, Mutation,
    err::{MutationAddError, basic::ItemNotMutatedError},
    sol::{SolCore, UndoStep},
    ud::{UItemId, UItemMutationRequest},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Drone<'sol> {
    pub fn mutate(&mut self, mutator_type_id: ItemTypeId) -> Result<Mutation<'_>, MutationAddError> {
        let mutation = UItemMutationRequest {
            mutator_type_aid: mutator_type_id.into_aid(),
            attrs: Vec::new(),
        };
        self.sol.internal_add_drone_mutation(self.uid, mutation)?;
        Ok(self.get_mutation().unwrap())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_drone_mutation(
        &mut self,
        drone_uid: UItemId,
        mutation: UItemMutationRequest,
    ) -> Result<(), ItemNotMutatedError> {
        // Checked before services are touched, so that failed requests do nothing
        let u_drone = self.u_data.items.get(drone_uid).dc_drone().unwrap();
        if u_drone.get_mutator_type_aid().is_some() {
            return Err(ItemNotMutatedError {
                item_id: u_drone.get_item_id(),
            });
        }
        SolCore::util_remove_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        let u_drone = self.u_data.items.get_mut(drone_uid).dc_drone_mut().unwrap();
        u_drone.mutate(mutation, self.u_data.src.get_rd()).unwrap();
        if self.undo.is_recording() {
            self.undo.record(UndoStep::DroneMutationAdded(drone_uid));
        }
        SolCore::util_update_item_radius_in_outgoing_projs(&mut self.u_data, drone_uid);
        SolCore::util_add_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, drone_uid);
        Ok(())
    }
}
