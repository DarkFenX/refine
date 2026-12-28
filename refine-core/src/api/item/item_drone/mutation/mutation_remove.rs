use crate::{
    sol::{SolCore, UndoStep},
    ud::{ItemMutationData, UItemId, err::ItemMutatedError},
};

impl SolCore {
    pub(in crate::api) fn internal_remove_drone_mutation(
        &mut self,
        drone_uid: UItemId,
    ) -> Result<(), ItemMutatedError> {
        // Checked before services are touched, so that failed requests do nothing
        let u_drone = self.u_data.items.get(drone_uid).dc_drone().unwrap();
        if u_drone.get_mutator_type_aid().is_none() {
            return Err(ItemMutatedError);
        }
        SolCore::util_remove_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        let u_drone = self.u_data.items.get_mut(drone_uid).dc_drone_mut().unwrap();
        let item_mutation_data = u_drone.unmutate(self.u_data.src.get_rd()).unwrap();
        if self.undo.is_recording() {
            self.undo
                .record_mutation(UndoStep::DroneMutationRemoved(drone_uid), item_mutation_data);
        }
        SolCore::util_update_item_radius_in_outgoing_projs(&mut self.u_data, drone_uid);
        SolCore::util_add_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, drone_uid);
        Ok(())
    }
    pub(in crate::api) fn internal_restore_drone_mutation(
        &mut self,
        drone_uid: UItemId,
        item_mutation_data: ItemMutationData,
    ) {
        SolCore::util_remove_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        let u_drone = self.u_data.items.get_mut(drone_uid).dc_drone_mut().unwrap();
        u_drone.restore_mutation(item_mutation_data, self.u_data.src.get_rd());
        SolCore::util_update_item_radius_in_outgoing_projs(&mut self.u_data, drone_uid);
        SolCore::util_add_drone(&mut self.u_data, &mut self.svc, drone_uid, &mut self.reuse.eupdates);
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, drone_uid);
    }
}
