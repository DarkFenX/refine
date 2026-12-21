use crate::{AttrId, ItemAttrValues, err::basic::ItemLoadedError, rd::RAttrId, sol::SolCore, ud::UItemId};

impl SolCore {
    pub(in crate::api) fn internal_get_item_attr(
        &mut self,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<ItemAttrValues, ItemLoadedError> {
        match self.internal_get_item_attr_calc(item_uid, attr_rid) {
            Ok(calc_vals) => Ok(ItemAttrValues::from_calc_attr_vals(calc_vals)),
            Err(error) => Err(ItemLoadedError::from_svc_err(error, &self.u_data.items)),
        }
    }
    pub(in crate::api) fn internal_get_item_attrs(
        &mut self,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = (AttrId, ItemAttrValues)>, ItemLoadedError> {
        match self.svc.iter_item_attr_vals(&self.u_data, item_uid) {
            Ok(attr_iter) => Ok(attr_iter.map(|(attr_rid, calc_vals)| {
                (
                    AttrId::from_aid(self.u_data.get_rd().get_attr_by_rid(attr_rid).aid),
                    ItemAttrValues::from_calc_attr_vals(calc_vals),
                )
            })),
            Err(error) => Err(ItemLoadedError::from_svc_err(error, &self.u_data.items)),
        }
    }
}
