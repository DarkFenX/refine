use crate::{
    EffectMode,
    ad::AEffectId,
    sol::{SolCore, UndoStep},
    ud::USkillKey,
};

impl SolCore {
    pub(in crate::api) fn internal_set_skill_effect_id_mode(
        &mut self,
        skill_key: USkillKey,
        effect_aid: AEffectId,
        effect_mode: EffectMode,
    ) {
        let USkillKey { fit_uid, type_aid } = skill_key;
        let old_effect_mode = self
            .u_data
            .fits
            .get(fit_uid)
            .skills
            .get_effect_mode_by_aid(&type_aid, &effect_aid);
        if old_effect_mode == effect_mode {
            return;
        }
        if self.undo.is_recording() {
            self.undo
                .record(UndoStep::SkillEffectMode(skill_key, effect_aid, old_effect_mode));
        }
        self.svc.notify_skill_unregistered(&self.u_data, skill_key);
        let fit_skills = &mut self.u_data.fits.get_mut(fit_uid).skills;
        fit_skills.set_effect_mode(type_aid, effect_aid, effect_mode, self.u_data.src.get_rd());
        self.svc.notify_skill_registered(&self.u_data, skill_key);
    }
    pub(in crate::api) fn internal_set_skill_effect_id_modes(
        &mut self,
        skill_key: USkillKey,
        effect_modes: impl Iterator<Item = (AEffectId, EffectMode)>,
    ) {
        let USkillKey { fit_uid, type_aid } = skill_key;
        let mut unregistered = false;
        for (effect_aid, effect_mode) in effect_modes {
            let fit_skills = &self.u_data.fits.get(fit_uid).skills;
            let old_effect_mode = fit_skills.get_effect_mode_by_aid(&type_aid, &effect_aid);
            if old_effect_mode == effect_mode {
                continue;
            }
            // Skill has to be unregistered before the first change
            if !unregistered {
                self.svc.notify_skill_unregistered(&self.u_data, skill_key);
                unregistered = true;
            }
            if self.undo.is_recording() {
                self.undo
                    .record(UndoStep::SkillEffectMode(skill_key, effect_aid, old_effect_mode));
            }
            let fit_skills = &mut self.u_data.fits.get_mut(fit_uid).skills;
            fit_skills.set_effect_mode(type_aid, effect_aid, effect_mode, self.u_data.src.get_rd());
        }
        if unregistered {
            self.svc.notify_skill_registered(&self.u_data, skill_key);
        }
    }
}
