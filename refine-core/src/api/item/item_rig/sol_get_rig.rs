use crate::{
    ItemId, ItemKind, Rig, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_rig(&mut self, item_id: &ItemId) -> Result<Rig<'_>, RigGetError> {
        let sol = self.inner_mut();
        let rig_uid = sol.u_data.items.get_uid_by_id::<RigGetError>(item_id, ItemKind::Rig)?;
        sol.u_data.items.get(rig_uid).dc_rig()?;
        Ok(Rig::new(sol, rig_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RigGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotRig(#[from] ItemKindMatchError),
}
