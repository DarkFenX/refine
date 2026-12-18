use super::{
    raw_mod_complete::{ModAffector, RawModifier},
    raw_mod_shared::RawModifierGen,
};
use crate::{
    svc::calc::skill::SkillModStrength,
    ud::{UFitId, USkillKey},
};

#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct SkillModAffector {
    pub(in crate::svc::calc) fit_uid: UFitId,
    pub(in crate::svc::calc) strength: SkillModStrength,
}
impl SkillModAffector {
    pub(in crate::svc::calc) fn get_skill_key(&self) -> USkillKey {
        USkillKey::new(self.fit_uid, self.strength.type_aid)
    }
}

/// Skill template: modifier of a skill which does not know the fit of the skill yet.
pub(in crate::svc::calc) type RawSkillModTemplate = RawModifierGen<SkillModStrength>;
impl RawSkillModTemplate {
    pub(in crate::svc::calc) fn complete_with_fit_uid(&self, fit_uid: UFitId) -> RawModifier {
        RawModifier {
            affector: ModAffector::Skill(SkillModAffector {
                fit_uid,
                strength: self.affector,
            }),
            body: self.body,
        }
    }
}
