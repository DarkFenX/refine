use crate::{
    ItemId,
    err::ItemGetError,
    stats::{ItemStats, SolStats},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> SolStats<'sol> {
    pub fn get_item(&mut self, item_id: &ItemId) -> Result<ItemStats<'_>, ItemGetError> {
        let item_ukey = self.sol.internal_get_sol_item_ukey(item_id)?;
        Ok(ItemStats::new(self.sol, item_ukey))
    }
}
