use crate::{
    ItemId,
    err::FleetItemGetError,
    stats::{FleetStats, ItemStats},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FleetStats<'sol> {
    pub fn get_item(&mut self, item_id: &ItemId) -> Result<ItemStats<'_>, FleetItemGetError> {
        let item_ukey = self.sol.internal_get_fleet_item_ukey(self.uid, item_id)?;
        Ok(ItemStats::new(self.sol, item_ukey))
    }
}
