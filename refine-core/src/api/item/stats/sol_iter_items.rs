use crate::{
    EntityIter,
    stats::{ItemStats, SolStats},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> SolStats<'sol> {
    /// Iterates over items stored directly on the sol or its fits (e.g. modules, but not their
    /// charges).
    pub fn iter_items(&mut self) -> EntityIter<'_, ItemStats<'_>> {
        let item_ukey = self.sol.internal_get_sol_item_ukeys();
        EntityIter::new(self.sol, item_ukey)
    }
}
