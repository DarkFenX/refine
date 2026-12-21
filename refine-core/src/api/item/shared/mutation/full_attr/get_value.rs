use crate::{FullMAttr, Value};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FullMAttr<'sol> {
    /// Return mutated attribute value.
    pub fn get_value(&self) -> Value {
        let attr_aid = &self.attr_aid;
        let attr_rid = self.sol.u_data.get_rd().get_attr_rid_by_aid(attr_aid).unwrap();
        *self
            .sol
            .u_data
            .items
            .get(self.item_uid)
            .get_r_item_flex_data()
            .unwrap()
            .attrs
            .get(&attr_rid)
            .unwrap()
    }
}
