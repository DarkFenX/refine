use crate::{
    ItemId, ItemKind, Sol, SwEffect,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_sw_effect(&mut self, item_id: &ItemId) -> Result<SwEffect<'_>, SwEffectGetError> {
        let sol = self.inner_mut();
        let sw_effect_uid = sol
            .u_data
            .items
            .get_uid_by_id::<SwEffectGetError>(item_id, ItemKind::SwEffect)?;
        sol.u_data.items.get(sw_effect_uid).dc_sw_effect()?;
        Ok(SwEffect::new(sol, sw_effect_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SwEffectGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotSwEffect(#[from] ItemKindMatchError),
}
