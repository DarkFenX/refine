use crate::{EntityIter, stats::ItemStats};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> ItemStats<'sol> {
    /// Iterates over item's sub-items, like module's charge, or fighter's autocharges.
    pub fn iter_subitems(&mut self) -> EntityIter<'_, ItemStats<'_>> {
        let sub_item_ukeys = self.sol.internal_get_item_subitem_ukeys(self.item_ukey);
        EntityIter::new(self.sol, sub_item_ukeys)
    }
}
