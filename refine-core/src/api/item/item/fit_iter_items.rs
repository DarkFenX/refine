use crate::{
    EntityIter, Fit, Item,
    sol::SolCore,
    ud::{UFitId, USkillKey, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Iterates over items stored directly on the fit (e.g. modules, but not their charges).
    pub fn iter_items(&mut self) -> EntityIter<'_, Item<'_>> {
        let item_ukeys = self.sol.internal_get_fit_item_ukeys(self.uid);
        EntityIter::new(self.sol, item_ukeys)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_get_fit_item_ukeys(&self, fit_uid: UFitId) -> Vec<UUnifiedItemKey> {
        let fit = self.u_data.fits.get(fit_uid);
        let skill_ukeys = fit
            .skills
            .type_ids()
            .map(|type_aid| UUnifiedItemKey::Skill(USkillKey::new(fit_uid, type_aid)));
        fit.iter_direct_normal_items()
            .map(UUnifiedItemKey::Item)
            .chain(skill_ukeys)
            .collect()
    }
}
