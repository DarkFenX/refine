use crate::{
    ItemId,
    err::basic::{ItemFoundError, ItemReceiveProjError},
    stats::FleetStats,
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone, Debug, thiserror::Error)]
pub enum StatFleetAppliedError {
    #[error(transparent)]
    ProjecteeNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ProjecteeCantTakeProjs(#[from] ItemReceiveProjError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FleetStats<'sol> {
    pub(super) fn get_stat_applied_projectee_uid(
        &self,
        projectee_item_id: &ItemId,
    ) -> Result<UItemId, StatFleetAppliedError> {
        let projectee_uid = self
            .sol
            .u_data
            .items
            .get_projectee_uid_by_id::<StatFleetAppliedError>(projectee_item_id)?;
        let projectee_u_item = self.sol.u_data.items.get(projectee_uid);
        if projectee_u_item.get_direct_physics().is_none() {
            return Err(ItemReceiveProjError {
                item_id: projectee_u_item.get_item_id(),
                item_kind: projectee_u_item.get_item_kind(),
            }
            .into());
        }
        Ok(projectee_uid)
    }
}
