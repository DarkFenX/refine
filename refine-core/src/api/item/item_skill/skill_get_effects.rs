use crate::{EffectId, ItemEffectInfo, err::basic::ItemLoadedError, sol::SolCore, ud::USkillKey};

impl SolCore {
    pub(in crate::api) fn internal_get_skill_effects(
        &self,
        skill_key: USkillKey,
    ) -> Result<impl ExactSizeIterator<Item = (EffectId, ItemEffectInfo)>, ItemLoadedError> {
        let skill_view = self.util_get_skill_view(skill_key)?;
        // Only item types detected as skills do something as skills
        let is_skill = skill_view.get_skill().is_some();
        let effect_infos = skill_view.item.base.effect_rids.iter().map(move |&effect_rid| {
            let effect = skill_view.r_data.get_effect_by_rid(effect_rid);
            let running = is_skill && skill_view.is_effect_running(effect);
            let mode = skill_view
                .fit_skills
                .get_effect_mode_by_rid(&skill_key.type_aid, effect_rid);
            (EffectId::from_aid(effect.aid), ItemEffectInfo { running, mode })
        });
        Ok(effect_infos)
    }
}
