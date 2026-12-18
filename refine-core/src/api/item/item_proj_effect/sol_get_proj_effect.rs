use crate::{
    ItemId, ItemKind, ProjEffect, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_proj_effect(&mut self, item_id: &ItemId) -> Result<ProjEffect<'_>, ProjEffectGetError> {
        let sol = self.inner_mut();
        let proj_effect_uid = sol
            .u_data
            .items
            .get_uid_by_id::<ProjEffectGetError>(item_id, ItemKind::ProjEffect)?;
        sol.u_data.items.get(proj_effect_uid).dc_proj_effect()?;
        Ok(ProjEffect::new(sol, proj_effect_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProjEffectGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotProjEffect(#[from] ItemKindMatchError),
}
