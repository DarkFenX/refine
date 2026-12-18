use crate::{EntityIter, Item, api::ItemSealed, sol::SolCore, ud::UUnifiedItemKey};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Item<'sol> {
    /// Iterates over item's sub-items, like module's charge, or fighter's autocharges.
    pub fn iter_subitems(&mut self) -> EntityIter<'_, Item<'_>> {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        let sub_item_ukeys = sol.internal_get_item_subitem_ukeys(item_ukey);
        EntityIter::new(sol, sub_item_ukeys)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_get_item_subitem_ukeys(&self, item_ukey: UUnifiedItemKey) -> Vec<UUnifiedItemKey> {
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => self
                .u_data
                .items
                .get(item_uid)
                .iter_charges()
                .map(UUnifiedItemKey::Item)
                .collect(),
            // Skills have no sub-items
            UUnifiedItemKey::Skill(..) => Vec::new(),
        }
    }
}
