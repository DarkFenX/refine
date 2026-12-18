use crate::{
    ItemId, ItemKind, Sol, Stance,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_stance(&mut self, item_id: &ItemId) -> Result<Stance<'_>, StanceGetError> {
        let sol = self.inner_mut();
        let stance_uid = sol
            .u_data
            .items
            .get_uid_by_id::<StanceGetError>(item_id, ItemKind::Stance)?;
        sol.u_data.items.get(stance_uid).dc_stance()?;
        Ok(Stance::new(sol, stance_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StanceGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotStance(#[from] ItemKindMatchError),
}
