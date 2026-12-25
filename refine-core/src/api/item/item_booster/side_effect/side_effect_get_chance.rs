use crate::{AttrId, SideEffect, UnitInterval};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> SideEffect<'sol> {
    /// Get side effect chance attribute ID.
    pub fn get_chance_attr_id(&self) -> AttrId {
        AttrId::from_aid(self.chance_attr_aid)
    }
    /// Get side effect chance.
    pub fn get_chance(&mut self) -> UnitInterval {
        let attr_rid = self
            .sol
            .u_data
            .get_rd()
            .get_attr_rid_by_aid(&self.chance_attr_aid)
            .unwrap();
        UnitInterval::from_value_clamped(
            self.sol
                .internal_get_item_attr_calc(self.item_uid, attr_rid)
                .unwrap()
                .modified_l2,
        )
    }
}
