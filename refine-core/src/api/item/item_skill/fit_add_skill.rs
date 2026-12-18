use crate::{
    Fit, ItemTypeId, Skill, SkillLevel,
    ad::AItemId,
    err::basic::SkillEveTypeError,
    sol::{SolCore, UndoStep},
    ud::{UFitId, UFitSkill, USkillKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn add_skill(&mut self, type_id: ItemTypeId, level: SkillLevel) -> Result<Skill<'_>, SkillAddError> {
        let skill_key = self.sol.internal_add_skill(self.uid, type_id.into_aid(), level)?;
        Ok(Skill::new(self.sol, skill_key))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SkillAddError {
    #[error(transparent)]
    SkillIdCollision(#[from] SkillEveTypeError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_skill(
        &mut self,
        fit_uid: UFitId,
        type_aid: AItemId,
        level: SkillLevel,
    ) -> Result<USkillKey, SkillEveTypeError> {
        let fit = self.u_data.fits.get(fit_uid);
        if let Some(fit_skill) = fit.skills.get(&type_aid) {
            return Err(SkillEveTypeError {
                type_id: ItemTypeId::from_aid(type_aid),
                fit_id: fit.id,
                item_id: fit_skill.item_id,
            });
        }
        let skill_key = USkillKey::new(fit_uid, type_aid);
        let fit_skill = UFitSkill {
            item_id: self.u_data.items.alloc_id(),
            level,
            enabled: true,
            has_emo_for_current_src: false,
        };
        self.util_put_skill(skill_key, fit_skill, None);
        if self.undo.is_recording() {
            self.undo.record(UndoStep::SkillAdded(skill_key));
        }
        Ok(skill_key)
    }
}
