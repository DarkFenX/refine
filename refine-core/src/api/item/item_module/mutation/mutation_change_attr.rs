use crate::{
    sol::{SolCore, UndoStep},
    ud::{UAttrMutationRequest, UItemId, err::ItemMutatedError},
};

impl SolCore {
    pub(in crate::api::item) fn internal_change_module_mutation_attr(
        &mut self,
        module_uid: UItemId,
        mut attr_mutation: UAttrMutationRequest,
    ) -> Result<(), ItemMutatedError> {
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        let new_roll = attr_mutation.roll;
        let changed_attr_rid = u_module.change_mutation_attr(self.u_data.src.get_rd(), &mut attr_mutation)?;
        // Request now carries replaced roll, which is the same if nothing changed
        if self.undo.is_recording() && attr_mutation.roll != new_roll {
            self.undo
                .record_mutation_attr_single(UndoStep::ModuleMutationAttrSingle(module_uid), attr_mutation);
        }
        if let Some(attr_rid) = changed_attr_rid {
            self.svc
                .notify_base_attr_value_changed(&self.u_data, module_uid, attr_rid);
        }
        Ok(())
    }
    pub(in crate::api::item) fn internal_change_module_mutation_attrs(
        &mut self,
        module_uid: UItemId,
        mut attr_mutations: Vec<UAttrMutationRequest>,
    ) -> Result<(), ItemMutatedError> {
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        self.reuse.changed_attr_rids.clear();
        u_module.change_mutation_attrs(
            self.u_data.src.get_rd(),
            &mut attr_mutations,
            &mut self.reuse.changed_attr_rids,
        )?;
        if self.undo.is_recording() {
            // Reversed just to handle multiple requests for the same attribute correctly
            attr_mutations.reverse();
            self.undo
                .record_mutation_attr_batch(UndoStep::ModuleMutationAttrBatch(module_uid), attr_mutations);
        }
        for &attr_rid in self.reuse.changed_attr_rids.iter() {
            self.svc
                .notify_base_attr_value_changed(&self.u_data, module_uid, attr_rid);
        }
        Ok(())
    }
    /// Should be used only for callers which paused recording.
    pub(in crate::api) fn internal_change_module_mutation_attrs_unrecorded(
        &mut self,
        module_uid: UItemId,
        attr_mutations: &[UAttrMutationRequest],
    ) -> Result<(), ItemMutatedError> {
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        self.reuse.changed_attr_rids.clear();
        u_module.change_mutation_attrs_unrecorded(
            self.u_data.src.get_rd(),
            attr_mutations,
            &mut self.reuse.changed_attr_rids,
        )?;
        for &attr_rid in self.reuse.changed_attr_rids.iter() {
            self.svc
                .notify_base_attr_value_changed(&self.u_data, module_uid, attr_rid);
        }
        Ok(())
    }
}
