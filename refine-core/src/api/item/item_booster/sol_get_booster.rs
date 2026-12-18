use crate::{
    Booster, ItemId, ItemKind, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_booster(&mut self, item_id: &ItemId) -> Result<Booster<'_>, BoosterGetError> {
        let sol = self.inner_mut();
        let booster_uid = sol
            .u_data
            .items
            .get_uid_by_id::<BoosterGetError>(item_id, ItemKind::Booster)?;
        sol.u_data.items.get(booster_uid).dc_booster()?;
        Ok(Booster::new(sol, booster_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum BoosterGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotBooster(#[from] ItemKindMatchError),
}
