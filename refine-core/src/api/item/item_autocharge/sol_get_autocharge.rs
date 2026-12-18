use crate::{
    Autocharge, ItemId, ItemKind, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_autocharge(&mut self, item_id: &ItemId) -> Result<Autocharge<'_>, AutochargeGetError> {
        let sol = self.inner_mut();
        let autocharge_uid = sol
            .u_data
            .items
            .get_uid_by_id::<AutochargeGetError>(item_id, ItemKind::Autocharge)?;
        sol.u_data.items.get(autocharge_uid).dc_autocharge()?;
        Ok(Autocharge::new(sol, autocharge_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AutochargeGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotAutocharge(#[from] ItemKindMatchError),
}
