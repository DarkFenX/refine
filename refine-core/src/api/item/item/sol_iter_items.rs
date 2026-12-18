use crate::{
    EntityIter, Item, Sol,
    sol::SolCore,
    ud::{UItem, USkillKey, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    /// Iterates over items stored directly on the sol or its fits (e.g. modules, but not their
    /// charges).
    pub fn iter_items(&mut self) -> EntityIter<'_, Item<'_>> {
        let sol = self.inner_mut();
        let item_ukeys = sol.internal_get_sol_item_ukeys();
        EntityIter::new(sol, item_ukeys)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_get_sol_item_ukeys(&self) -> Vec<UUnifiedItemKey> {
        let item_ukeys = self
            .u_data
            .items
            .iter()
            .filter(|(_, u_item)| !matches!(u_item, UItem::Charge(..) | UItem::Autocharge(..)))
            .map(|(item_uid, _)| UUnifiedItemKey::Item(item_uid));
        // Skills are not stored as items, but are exposed as items
        let skill_ukeys = self.u_data.fits.iter().flat_map(|(fit_uid, fit)| {
            fit.skills
                .type_ids()
                .map(move |type_aid| UUnifiedItemKey::Skill(USkillKey::new(fit_uid, type_aid)))
        });
        item_ukeys.chain(skill_ukeys).collect()
    }
}
