use crate::{
    ItemId,
    err::FitItemGetError,
    stats::{FitStats, ItemStats},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FitStats<'sol> {
    pub fn get_item(&mut self, item_id: &ItemId) -> Result<ItemStats<'_>, FitItemGetError> {
        let item_ukey = self.sol.internal_get_fit_item_ukey(self.uid, item_id)?;
        Ok(ItemStats::new(self.sol, item_ukey))
    }
}
