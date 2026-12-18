use crate::{
    sol::SolCore,
    ud::{UEffectModes, UFitSkill, USkillKey},
};

impl SolCore {
    pub(in crate::api) fn util_put_skill(
        &mut self,
        skill_key: USkillKey,
        fit_skill: UFitSkill,
        effect_modes: Option<Box<UEffectModes>>,
    ) {
        let fit_skills = &mut self.u_data.fits.get_mut(skill_key.fit_uid).skills;
        fit_skills.insert(skill_key.type_aid, fit_skill);
        if let Some(effect_modes) = effect_modes {
            fit_skills.restore_effect_modes(skill_key.type_aid, *effect_modes);
        }
        self.u_data.items.add_skill(fit_skill.item_id, skill_key);
        self.svc.notify_skill_added(&self.u_data, skill_key);
    }
    pub(in crate::api) fn util_take_skill(&mut self, skill_key: USkillKey) -> (UFitSkill, Option<Box<UEffectModes>>) {
        self.svc.notify_skill_removed(&self.u_data, skill_key);
        let fit_skills = &mut self.u_data.fits.get_mut(skill_key.fit_uid).skills;
        let (fit_skill, effect_modes) = fit_skills.remove(&skill_key.type_aid).unwrap();
        self.u_data.items.remove_skill(&fit_skill.item_id);
        (fit_skill, effect_modes.map(Box::new))
    }
}
