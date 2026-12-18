use crate::{
    FitId, ItemCommon, SkillLevel,
    api::ItemSealed,
    sol::SolCore,
    ud::{USkillKey, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct Skill<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) key: USkillKey,
}
impl<'sol> Skill<'sol> {
    pub fn get_fit_id(&self) -> FitId {
        self.sol.u_data.fits.get_ext_id_by_int_id(self.key.fit_uid)
    }
    pub fn get_level(&self) -> SkillLevel {
        self.sol.u_data.get_fit_skill(self.key).level
    }
    pub fn get_state(&self) -> bool {
        self.sol.u_data.get_fit_skill(self.key).enabled
    }
}
impl<'sol> ItemCommon for Skill<'sol> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Skill<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, key: USkillKey) -> Self {
        Self { sol, key }
    }
}
impl<'sol> ItemSealed for Skill<'sol> {
    fn get_ukey(&self) -> UUnifiedItemKey {
        UUnifiedItemKey::Skill(self.key)
    }
    fn get_sol(&self) -> &SolCore {
        self.sol
    }
    fn get_sol_mut(&mut self) -> &mut SolCore {
        self.sol
    }
}
