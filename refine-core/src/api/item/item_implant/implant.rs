use crate::{
    FitId, ItemCommon, SlotIndex,
    api::ItemSealed,
    sol::SolCore,
    ud::{UImplant, UItemId, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct Implant<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) uid: UItemId,
}
impl<'sol> Implant<'sol> {
    pub fn get_fit_id(&self) -> FitId {
        let fit_uid = get_u_implant(self.sol, self.uid).get_fit_uid();
        self.sol.u_data.fits.get_ext_id_by_int_id(fit_uid)
    }
    pub fn get_slot(&self) -> Option<SlotIndex> {
        get_u_implant(self.sol, self.uid).get_r_item_base()?.implant_slot
    }
    pub fn get_state(&self) -> bool {
        get_u_implant(self.sol, self.uid).get_implant_state()
    }
}
impl<'sol> ItemCommon for Implant<'sol> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Implant<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, uid: UItemId) -> Self {
        Self { sol, uid }
    }
}
impl<'sol> ItemSealed for Implant<'sol> {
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

fn get_u_implant(sol: &SolCore, implant_uid: UItemId) -> &UImplant {
    sol.u_data.items.get(implant_uid).dc_implant().unwrap()
}
