use crate::{EffectId, EffectMode, sol::SolCore, ud::USkillKey};

impl SolCore {
    pub(in crate::api) fn internal_get_skill_effect_mode_overrides(
        &self,
        skill_key: USkillKey,
    ) -> Vec<(EffectId, EffectMode)> {
        let fit_skills = &self.u_data.fits.get(skill_key.fit_uid).skills;
        match fit_skills.iter_effect_mode_overrides(&skill_key.type_aid) {
            Some(overrides) => overrides
                .map(|(effect_aid, effect_mode)| (EffectId::from_aid(effect_aid), effect_mode))
                .collect(),
            None => Vec::new(),
        }
    }
}
