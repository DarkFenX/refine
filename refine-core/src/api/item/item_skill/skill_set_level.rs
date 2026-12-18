use crate::{
    Skill, SkillLevel,
    sol::{SolCore, UndoStep},
    ud::USkillKey,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Skill<'sol> {
    pub fn set_level(&mut self, level: SkillLevel) {
        self.sol.internal_set_skill_level(self.key, level);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_skill_level(&mut self, skill_key: USkillKey, level: SkillLevel) {
        let fit_skills = &mut self.u_data.fits.get_mut(skill_key.fit_uid).skills;
        let fit_skill = fit_skills.get_mut(&skill_key.type_aid).unwrap();
        let old_level = fit_skill.level;
        if old_level == level {
            return;
        }
        if self.undo.is_recording() {
            self.undo.record(UndoStep::SkillLevel(skill_key, old_level));
        }
        fit_skill.level = level;
        self.svc.notify_skill_level_changed(&self.u_data, skill_key, old_level);
    }
}
