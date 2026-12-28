use crate::{
    ItemTypeId, Module,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data. If
    /// item is mutated, base item type ID is updated.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_module_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_module_type_aid(&mut self, module_uid: UItemId, type_aid: AItemId) {
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        let old_type_aid = u_module.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        // All base types a mutator applies to share mutated item type, in which case only attribute
        // values can change. Effective mutation is checked here, so that type changes of unmutated
        // items, the most common ones, do not pay for the call
        self.reuse.changed_attr_rids.clear();
        if u_module.get_mutation_data().is_some_and(|v| v.is_effective())
            && u_module.try_set_base_type_aid_inplace(
                type_aid,
                self.u_data.src.get_rd(),
                &mut self.reuse.changed_attr_rids,
            )
        {
            if self.undo.is_recording() {
                self.undo.record(UndoStep::ModuleType(module_uid, old_type_aid));
            }
            for &attr_rid in self.reuse.changed_attr_rids.iter() {
                self.svc
                    .notify_base_attr_value_changed(&self.u_data, module_uid, attr_rid);
            }
            return;
        }
        let charge_uid = SolCore::util_detach_module_with_charge(
            &mut self.u_data,
            &mut self.svc,
            module_uid,
            &mut self.reuse.eupdates,
        );
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        u_module.set_base_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ModuleType(module_uid, old_type_aid));
        }
        SolCore::util_reattach_module_with_charge(
            &mut self.u_data,
            &mut self.svc,
            module_uid,
            charge_uid,
            &mut self.reuse.eupdates,
        );
    }
}
