use super::is_effect_projectable;
use crate::{
    sol::SolCore,
    svc::Svc,
    ud::{UData, UItemId, UProjData},
};

impl SolCore {
    /// Updates services when a projection is added to an item which is already there.
    ///
    /// When items with projections are added or removed, there is no need to call this and removal
    /// method: their effects start or stop, which handles projections as well.
    pub(in crate::api) fn util_add_item_projection(
        u_data: &UData,
        svc: &mut Svc,
        projector_uid: UItemId,
        projectee_uid: UItemId,
        proj_data: Option<UProjData>,
    ) {
        let projector_u_item = u_data.items.get(projector_uid);
        let projectee_u_item = u_data.items.get(projectee_uid);
        if let Some(reffs) = projector_u_item.get_reffs() {
            for effect_rid in reffs.iter() {
                let r_effect = u_data.get_rd().get_effect_by_rid(effect_rid);
                if is_effect_projectable(projector_u_item, r_effect) {
                    svc.notify_effect_projected(
                        u_data,
                        projector_uid,
                        projector_u_item,
                        r_effect,
                        projectee_uid,
                        projectee_u_item,
                        proj_data,
                    );
                }
            }
        }
    }
    /// Updates services when a projection is removed from an item which stays there.
    pub(in crate::api) fn util_remove_item_projection(
        u_data: &UData,
        svc: &mut Svc,
        projector_uid: UItemId,
        projectee_uid: UItemId,
    ) {
        let projector_u_item = u_data.items.get(projector_uid);
        let projectee_u_item = u_data.items.get(projectee_uid);
        if let Some(reffs) = projector_u_item.get_reffs() {
            for effect_rid in reffs.iter() {
                let r_effect = u_data.get_rd().get_effect_by_rid(effect_rid);
                if is_effect_projectable(projector_u_item, r_effect) {
                    svc.notify_effect_unprojected(
                        u_data,
                        projector_uid,
                        projector_u_item,
                        r_effect,
                        projectee_uid,
                        projectee_u_item,
                    );
                }
            }
        }
    }
    pub(in crate::api) fn util_change_item_proj_data(
        u_data: &UData,
        svc: &mut Svc,
        projector_uid: UItemId,
        projectee_uid: UItemId,
        proj_data: Option<UProjData>,
    ) {
        let projector_u_item = u_data.items.get(projector_uid);
        let projectee_u_item = u_data.items.get(projectee_uid);
        if let Some(reffs) = projector_u_item.get_reffs() {
            for effect_rid in reffs.iter() {
                let r_effect = u_data.get_rd().get_effect_by_rid(effect_rid);
                if is_effect_projectable(projector_u_item, r_effect) {
                    svc.notify_effect_proj_data_changed(
                        u_data,
                        projector_uid,
                        r_effect.rid,
                        projectee_uid,
                        projectee_u_item,
                        proj_data,
                    );
                }
            }
        }
    }
}
