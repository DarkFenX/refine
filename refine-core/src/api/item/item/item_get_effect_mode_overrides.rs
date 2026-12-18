use crate::{EffectId, EffectMode, sol::SolCore, ud::UItemId};

impl SolCore {
    pub(in crate::api) fn internal_get_item_effect_mode_overrides(
        &self,
        item_uid: UItemId,
    ) -> impl ExactSizeIterator<Item = (EffectId, EffectMode)> {
        self.u_data
            .items
            .get(item_uid)
            .iter_effect_mode_overrides()
            .map(|(effect_aid, effect_mode)| (EffectId::from_aid(effect_aid), effect_mode))
    }
}
