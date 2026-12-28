use crate::{
    ItemTypeId, Ship,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Ship<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_ship_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_ship_type_aid(&mut self, ship_uid: UItemId, type_aid: AItemId) {
        let u_item = self.u_data.items.get(ship_uid);
        let old_type_aid = u_item.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        SolCore::util_remove_ship(&mut self.u_data, &mut self.svc, ship_uid, &mut self.reuse.eupdates);
        let u_ship = self.u_data.items.get_mut(ship_uid).dc_ship_mut().unwrap();
        let fit_uid = u_ship.get_fit_uid();
        u_ship.set_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo.record(UndoStep::ShipType(ship_uid, old_type_aid));
        }
        // Update on-fit ship kind
        let ship_kind = u_ship.get_ship_kind();
        let u_fit = self.u_data.fits.get_mut(fit_uid);
        u_fit.ship_kind = ship_kind;
        SolCore::util_add_ship(&mut self.u_data, &mut self.svc, ship_uid, &mut self.reuse.eupdates);
        // Update projections outgoing from on-ship items, and incoming to the ship
        SolCore::util_update_ship_outgoing_projs(&mut self.u_data, &mut self.svc, fit_uid);
        SolCore::util_update_item_radius_in_incoming_projs(&mut self.u_data, &mut self.svc, ship_uid);
    }
}
