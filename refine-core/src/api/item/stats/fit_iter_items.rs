use crate::{
    EntityIter,
    stats::{FitStats, ItemStats},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FitStats<'sol> {
    /// Iterates over items stored directly on the fit (e.g. modules, but not their charges).
    pub fn iter_items(&mut self) -> EntityIter<'_, ItemStats<'_>> {
        let item_ukeys = self.sol.internal_get_fit_item_ukeys(self.uid);
        EntityIter::new(self.sol, item_ukeys)
    }
}
