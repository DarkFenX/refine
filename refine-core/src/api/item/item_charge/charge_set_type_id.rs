use crate::{
    Charge, ItemTypeId,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Charge<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_charge_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_charge_type_aid(&mut self, charge_uid: UItemId, type_aid: AItemId) {
        let u_item = self.u_data.items.get(charge_uid);
        let old_type_aid = u_item.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        SolCore::util_remove_charge(&mut self.u_data, &mut self.svc, charge_uid, &mut self.reuse.eupdates);
        let u_charge = self.u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
        u_charge.set_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ChargeType(charge_uid, old_type_aid));
        }
        SolCore::util_add_charge(&mut self.u_data, &mut self.svc, charge_uid, &mut self.reuse.eupdates);
    }
}
