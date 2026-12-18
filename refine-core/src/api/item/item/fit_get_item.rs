use crate::{
    Fit, FitId, Item, ItemId,
    err::basic::ItemFoundError,
    sol::SolCore,
    ud::{UFitId, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn get_item(&mut self, item_id: &ItemId) -> Result<Item<'_>, FitItemGetError> {
        let item_ukey = self.sol.internal_get_fit_item_ukey(self.uid, item_id)?;
        Ok(Item::new(self.sol, item_ukey))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FitItemGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error("item {1} is not on fit {0}")]
    ItemIsNotOnThisFit(FitId, ItemId),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_get_fit_item_ukey(
        &self,
        fit_uid: UFitId,
        item_id: &ItemId,
    ) -> Result<UUnifiedItemKey, FitItemGetError> {
        let item_ukey = self.u_data.items.get_ukey_by_id_err(item_id)?;
        let item_fit_uid = match item_ukey {
            UUnifiedItemKey::Item(item_uid) => self.u_data.items.get(item_uid).get_fit_uid(),
            UUnifiedItemKey::Skill(skill_key) => Some(skill_key.fit_uid),
        };
        if item_fit_uid != Some(fit_uid) {
            return Err(FitItemGetError::ItemIsNotOnThisFit(
                self.u_data.fits.get_ext_id_by_int_id(fit_uid),
                *item_id,
            ));
        }
        Ok(item_ukey)
    }
}
