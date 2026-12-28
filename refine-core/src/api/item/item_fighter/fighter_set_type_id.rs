use crate::{
    Fighter, ItemTypeId,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fighter<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_fighter_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_fighter_type_aid(&mut self, fighter_uid: UItemId, type_aid: AItemId) {
        let u_item = self.u_data.items.get(fighter_uid);
        let old_type_aid = u_item.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        // Autocharges are defined by fighter type, so they are replaced. While recording, IDs of
        // old ones go to the log, so that rollback can put them back with their IDs and states
        let old_autocharge_uids = SolCore::util_detach_item_autocharges(
            &mut self.u_data,
            &mut self.svc,
            fighter_uid,
            &mut self.reuse.eupdates,
        );
        for &autocharge_uid in old_autocharge_uids.iter() {
            self.internal_discard_subitem(autocharge_uid);
        }
        SolCore::util_remove_fighter(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        let u_fighter = self.u_data.items.get_mut(fighter_uid).dc_fighter_mut().unwrap();
        u_fighter.set_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo
                .record_autocharges(UndoStep::FighterType(fighter_uid, old_type_aid), old_autocharge_uids);
        }
        // Update just fighter, autocharges will copy updated projection ranges
        SolCore::util_update_item_radius_in_outgoing_projs(&mut self.u_data, fighter_uid);
        SolCore::util_add_fighter_with_acs(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, fighter_uid);
    }
    /// Puts back fighter type replaced by a type change, along with autocharges of that type.
    pub(in crate::api) fn internal_restore_fighter_type_aid(
        &mut self,
        fighter_uid: UItemId,
        type_aid: AItemId,
        autocharge_uids: Vec<UItemId>,
    ) {
        SolCore::util_remove_fighter_with_acs(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        for &autocharge_uid in autocharge_uids.iter() {
            self.u_data.items.reattach(autocharge_uid);
        }
        let u_fighter = self.u_data.items.get_mut(fighter_uid).dc_fighter_mut().unwrap();
        u_fighter.set_type_aid(type_aid, self.u_data.src.get_rd());
        SolCore::util_update_item_radius_in_outgoing_projs(&mut self.u_data, fighter_uid);
        SolCore::util_add_fighter(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        SolCore::util_reattach_item_autocharges(
            &mut self.u_data,
            &mut self.svc,
            autocharge_uids,
            &mut self.reuse.eupdates,
        );
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, fighter_uid);
    }
}
