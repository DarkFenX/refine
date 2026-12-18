use crate::{EntityIter, Fit, Skill, ud::USkillKey};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn iter_skills(&mut self) -> EntityIter<'_, Skill<'_>> {
        let fit_skills = &self.sol.u_data.fits.get(self.uid).skills;
        let skill_keys = fit_skills
            .type_ids()
            .map(|type_aid| USkillKey::new(self.uid, type_aid))
            .collect();
        EntityIter::new(self.sol, skill_keys)
    }
}
