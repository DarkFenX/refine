use crate::{
    sol::SolCore,
    svc::Svc,
    ud::{UData, UItemId, UPhysics},
};

impl SolCore {
    pub(in crate::api) fn internal_restore_ship_physics(&mut self, ship_uid: UItemId, physics: UPhysics) {
        let u_ship = self.u_data.items.get_mut(ship_uid).dc_ship_mut().unwrap();
        *u_ship.get_physics_mut() = physics;
        SolCore::util_update_ship_physics(&mut self.u_data, &mut self.svc, ship_uid);
    }
    // Compiler keeps it out of line with 3 callers; inlined, ship physics changes are cheaper
    #[inline(always)]
    pub(super) fn util_update_ship_physics(u_data: &mut UData, svc: &mut Svc, ship_uid: UItemId) {
        let u_ship = u_data.items.get(ship_uid).dc_ship().unwrap();
        let fit_uid = u_ship.get_fit_uid();
        let u_ship_physics = *u_ship.get_physics();
        // Handle outgoing projections
        SolCore::util_update_ship_outgoing_projs(u_data, svc, fit_uid);
        // Handle incoming projections
        SolCore::util_update_physics_for_incoming(u_data, svc, ship_uid, u_ship_physics);
    }
}
