use crate::{AbilityId, Count, EffectId, ad::AAbilId, sol::SolCore, ud::UItemId};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Fighter ability which allows changing its state.
pub struct Ability<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) fighter_uid: UItemId,
    pub(super) abil_aid: AAbilId,
}
impl<'sol> Ability<'sol> {
    pub fn get_id(&self) -> AbilityId {
        AbilityId::from_aid(self.abil_aid)
    }
    pub fn get_effect_id(&self) -> EffectId {
        // Only abilities which exist in source are exposed by API, just unwrap
        let r_abil = self.sol.u_data.get_rd().get_ability_by_aid(&self.abil_aid).unwrap();
        EffectId::from_aid(r_abil.effect_aid)
    }
    pub fn get_charge_count(&self) -> Option<Count> {
        let abil_aid = &self.abil_aid;
        // Only abilities which exist in source are exposed by API, just unwrap
        let r_abil = self.sol.u_data.get_rd().get_ability_by_aid(abil_aid).unwrap();
        let u_fighter = self.sol.u_data.items.get(self.fighter_uid).dc_fighter().unwrap();
        u_fighter
            .get_r_item_base()?
            .get_effect_data(r_abil.effect_rid)
            .ability_charge_count
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Ability<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, fighter_uid: UItemId, abil_aid: AAbilId) -> Self {
        Self {
            sol,
            fighter_uid,
            abil_aid,
        }
    }
}
