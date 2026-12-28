use itertools::Itertools;

use crate::{
    PValue,
    sol::SolCore,
    svc::Svc,
    ud::{UData, UItemId},
};

impl SolCore {
    /// Has to be used while the item is not in services, they get updated data when it is added.
    pub(in crate::api) fn util_update_item_radius_in_outgoing_projs(u_data: &mut UData, item_uid: UItemId) {
        let u_item = u_data.items.get_mut(item_uid);
        let item_radius = u_item.get_r_item_base().map(|v| v.radius).unwrap_or(PValue::ZERO);
        for u_proj_data in u_item.get_projs_mut().unwrap().iter_datas_mut() {
            u_proj_data.update_src_radius(item_radius);
        }
    }
    /// Has to be used when the item is in services.
    pub(in crate::api) fn util_update_item_radius_in_incoming_projs(
        u_data: &mut UData,
        svc: &mut Svc,
        item_uid: UItemId,
    ) {
        let u_item = u_data.items.get(item_uid);
        let item_radius = u_item.get_r_item_base().map(|v| v.radius).unwrap_or(PValue::ZERO);
        for projector_uid in u_item.iter_in_projs().unwrap().collect_vec() {
            let projector_u_item = u_data.items.get_mut(projector_uid);
            if let Some(u_proj_data) = projector_u_item.get_projs_mut().unwrap().get_proj_data_mut(item_uid)
                && u_proj_data.update_tgt_radius(item_radius)
            {
                let u_proj_data = Some(*u_proj_data);
                SolCore::util_change_item_proj_data(u_data, svc, projector_uid, item_uid, u_proj_data);
            }
        }
    }
}
