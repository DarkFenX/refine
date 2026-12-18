use crate::{
    ItemId, Proj,
    err::{ProjGetError, basic::ProjFoundError},
    sol::SolCore,
    ud::{UItemId, UUnifiedItemKey},
};

impl SolCore {
    pub(in crate::api::item) fn internal_get_proj(
        &mut self,
        projector_uid: UItemId,
        projectee_item_id: &ItemId,
    ) -> Result<Proj<'_>, ProjGetError> {
        let projectee_uid = match self.u_data.items.get_ukey_by_id_err(projectee_item_id)? {
            UUnifiedItemKey::Item(projectee_uid) => projectee_uid,
            // Skills are not items, and cannot be targets of projections
            UUnifiedItemKey::Skill(..) => {
                return Err(ProjFoundError {
                    projector_item_id: self.u_data.items.get_id_by_uid(projector_uid),
                    projectee_item_id: *projectee_item_id,
                }
                .into());
            }
        };
        match self
            .u_data
            .items
            .get(projector_uid)
            .get_projs()
            .unwrap()
            .contains(projectee_uid)
        {
            true => Ok(Proj::new(self, projector_uid, projectee_uid)),
            false => Err(ProjFoundError {
                projector_item_id: self.u_data.items.get_id_by_uid(projector_uid),
                projectee_item_id: *projectee_item_id,
            }
            .into()),
        }
    }
}
