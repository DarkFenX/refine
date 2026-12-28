use crate::{
    Charge, ItemTypeId, Module,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::{UCharge, UData, UItem, UItemId, UModule},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    /// Set charge, replacing current one with a new item.
    pub fn set_charge_type_id(&mut self, charge_type_id: ItemTypeId) -> Charge<'_> {
        let charge_uid = self.sol.internal_set_module_charge(self.uid, charge_type_id.into_aid());
        Charge::new(self.sol, charge_uid)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_module_charge(
        &mut self,
        module_uid: UItemId,
        charge_type_aid: AItemId,
    ) -> UItemId {
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        let fit_uid = u_module.get_fit_uid();
        let activated = match u_module.get_charge_uid() {
            // Use data from old charge for activation, if it is available
            Some(old_charge_uid) => {
                let old_u_charge = self.u_data.items.get(old_charge_uid).dc_charge().unwrap();
                let activated = old_u_charge.get_activated();
                self.internal_remove_charge(old_charge_uid);
                activated
            }
            // Otherwise calculate from scratch
            None => is_activating_charge(&self.u_data, u_module),
        };
        // Set new charge
        let charge_item_id = self.u_data.items.alloc_id();
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        let u_charge = UCharge::new(
            charge_item_id,
            charge_type_aid,
            fit_uid,
            module_uid,
            // Charge projects whatever its module projects
            u_module.get_projs().clone(),
            activated,
            false,
            self.u_data.get_rd(),
        );
        let charge_u_item = UItem::Charge(u_charge);
        let charge_uid = self.u_data.items.add(charge_u_item);
        SolCore::util_add_charge(&mut self.u_data, &mut self.svc, charge_uid, &mut self.reuse.eupdates);
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ChargeAdded(charge_uid));
        }
        charge_uid
    }
    pub(in crate::api) fn internal_reattach_charge(&mut self, charge_uid: UItemId) {
        self.u_data.items.reattach(charge_uid);
        let u_charge = self.u_data.items.get(charge_uid).dc_charge().unwrap();
        let u_module = self.u_data.items.get(u_charge.get_cont_item_uid()).dc_module().unwrap();
        // Effects of the module could change if the source was switched
        let activated = is_activating_charge(&self.u_data, u_module);
        let u_charge = self.u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
        u_charge.set_activated(activated);
        SolCore::util_add_charge(&mut self.u_data, &mut self.svc, charge_uid, &mut self.reuse.eupdates);
    }
}

fn is_activating_charge(u_data: &UData, u_module: &UModule) -> bool {
    match u_module.get_r_item_base() {
        Some(rib) if let Some(defeff_rid) = rib.defeff_rid => {
            u_data.get_rd().get_effect_by_rid(defeff_rid).activates_charge()
                && u_module.get_reffs().is_some_and(|v| v.contains(defeff_rid))
        }
        _ => false,
    }
}
