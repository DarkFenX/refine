use crate::{
    ItemTypeId, Skill,
    ad::AItemId,
    err::basic::SkillEveTypeError,
    sol::{SolCore, UndoStep},
    ud::USkillKey,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Skill<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) -> Result<(), SkillTypeIdSetError> {
        self.key = self.sol.internal_set_skill_type_aid(self.key, type_id.into_aid())?;
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SkillTypeIdSetError {
    #[error(transparent)]
    SkillIdCollision(#[from] SkillEveTypeError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_skill_type_aid(
        &mut self,
        skill_key: USkillKey,
        type_aid: AItemId,
    ) -> Result<USkillKey, SkillEveTypeError> {
        let old_type_aid = skill_key.type_aid;
        if old_type_aid == type_aid {
            return Ok(skill_key);
        }
        // Check for collisions before doing anything
        let fit = self.u_data.fits.get(skill_key.fit_uid);
        if let Some(fit_skill) = fit.skills.get(&type_aid) {
            return Err(SkillEveTypeError {
                type_id: ItemTypeId::from_aid(type_aid),
                fit_id: fit.id,
                item_id: fit_skill.item_id,
            });
        }
        // The skill keeps everything but its type, item ID included
        let (fit_skill, effect_modes) = self.util_take_skill(skill_key);
        let new_skill_key = USkillKey::new(skill_key.fit_uid, type_aid);
        self.util_put_skill(new_skill_key, fit_skill, effect_modes);
        if self.undo.is_recording() {
            self.undo.record(UndoStep::SkillType(new_skill_key, old_type_aid));
        }
        Ok(new_skill_key)
    }
}
