use itertools::Itertools;

use crate::{
    sol::SolCore,
    svc::Svc,
    ud::{UData, UItemId, UPhysics},
};

impl SolCore {
    // Compiler keeps it out of line with 3 callers; inlined, physics changes are cheaper
    #[inline(always)]
    pub(in crate::api) fn util_update_physics_for_incoming(
        u_data: &mut UData,
        svc: &mut Svc,
        item_uid: UItemId,
        physics: UPhysics,
    ) {
        for projector_uid in u_data.items.get(item_uid).iter_in_projs().unwrap().collect_vec() {
            let projector_u_item = u_data.items.get_mut(projector_uid);
            if let Some(proj_data) = projector_u_item.get_projs_mut().unwrap().get_proj_data_mut(item_uid) {
                proj_data.update_tgt_physics(physics);
                let proj_data = *proj_data;
                SolCore::util_change_item_proj_data(u_data, svc, projector_uid, item_uid, Some(proj_data));
            }
        }
    }
}
