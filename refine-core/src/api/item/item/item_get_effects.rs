use crate::{EffectId, ItemEffectInfo, err::basic::ItemLoadedError, sol::SolCore, ud::UItemId};

impl SolCore {
    pub(in crate::api) fn internal_get_item_effects(
        &self,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = (EffectId, ItemEffectInfo)>, ItemLoadedError> {
        let item = self.u_data.items.get(item_uid);
        let (effect_rids, reffs) = match (item.get_r_item_base(), item.get_reffs()) {
            (Some(item_rib), Some(reffs)) => (item_rib.effect_rids.iter(), reffs),
            _ => {
                return Err(ItemLoadedError {
                    item_id: item.get_item_id(),
                });
            }
        };
        let effect_infos = effect_rids.map(move |&effect_rid| {
            let effect_aid = self.u_data.get_rd().get_effect_by_rid(effect_rid).aid;
            let running = reffs.contains(effect_rid);
            let mode = item.get_effect_mode_by_rid(effect_rid);
            (EffectId::from_aid(effect_aid), ItemEffectInfo { running, mode })
        });
        Ok(effect_infos)
    }
}
