use crate::{
    Coordinates, FitId, ItemCommon, Movement,
    api::ItemSealed,
    sol::SolCore,
    ud::{UItemId, UShip, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct Ship<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) uid: UItemId,
}
impl<'sol> Ship<'sol> {
    pub fn get_fit_id(&self) -> FitId {
        let fit_uid = get_u_ship(self.sol, self.uid).get_fit_uid();
        self.sol.u_data.fits.get_ext_id_by_int_id(fit_uid)
    }
    pub fn get_state(&self) -> bool {
        get_u_ship(self.sol, self.uid).get_ship_state()
    }
    pub fn get_coordinates(&self) -> Coordinates {
        Coordinates::from_xyz(get_u_ship(self.sol, self.uid).get_physics().coordinates)
    }
    pub fn get_movement(&self) -> Movement {
        Movement::from_u_physics(get_u_ship(self.sol, self.uid).get_physics())
    }
}
impl<'sol> ItemCommon for Ship<'sol> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Ship<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, uid: UItemId) -> Self {
        Self { sol, uid }
    }
}
impl<'sol> ItemSealed for Ship<'sol> {
    fn get_ukey(&self) -> UUnifiedItemKey {
        UUnifiedItemKey::Item(self.uid)
    }
    fn get_sol(&self) -> &SolCore {
        self.sol
    }
    fn get_sol_mut(&mut self) -> &mut SolCore {
        self.sol
    }
}

fn get_u_ship(sol: &SolCore, ship_uid: UItemId) -> &UShip {
    sol.u_data.items.get(ship_uid).dc_ship().unwrap()
}
