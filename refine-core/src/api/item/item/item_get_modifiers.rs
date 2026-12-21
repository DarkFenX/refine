use crate::{AttrId, Modification, err::basic::ItemLoadedError, rd::RAttrId, sol::SolCore, ud::UItemId};

impl SolCore {
    pub(in crate::api) fn internal_get_item_attr_modifiers(
        &mut self,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<impl ExactSizeIterator<Item = Modification>, ItemLoadedError> {
        match self.svc.iter_item_attr_mods(&self.u_data, item_uid, attr_rid) {
            Ok(modifications) => Ok(modifications),
            Err(error) => Err(ItemLoadedError::from_svc_err(error, &self.u_data.items)),
        }
    }
    pub(in crate::api) fn internal_get_item_all_modifiers(
        &mut self,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = (AttrId, Vec<Modification>)>, ItemLoadedError> {
        match self.svc.iter_item_all_mods(&self.u_data, item_uid) {
            Ok(mods_iter) => Ok(mods_iter.map(|(attr_rid, modifications)| {
                (
                    AttrId::from_aid(self.u_data.get_rd().get_attr_by_rid(attr_rid).aid),
                    modifications,
                )
            })),
            Err(error) => Err(ItemLoadedError::from_svc_err(error, &self.u_data.items)),
        }
    }
}
