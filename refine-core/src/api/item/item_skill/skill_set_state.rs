use crate::{
    Skill,
    sol::{SolCore, UndoStep},
    ud::USkillKey,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Skill<'sol> {
    pub fn set_state(&mut self, state: bool) {
        self.sol.internal_set_skill_state(self.key, state);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_skill_state(&mut self, skill_key: USkillKey, state: bool) {
        let fit_skill = self.u_data.get_fit_skill(skill_key);
        if fit_skill.enabled == state {
            return;
        }
        if self.undo.is_recording() {
            self.undo.record(UndoStep::SkillState(skill_key, fit_skill.enabled));
        }
        self.u_data.get_fit_skill_mut(skill_key).enabled = state;
        self.svc.notify_skill_effects_changed(&self.u_data, skill_key);
    }
}
