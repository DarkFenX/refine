use crate::{svc::EffectSpec, ud::USkillKey};

#[derive(Copy, Clone)]
pub(crate) enum ModSource {
    Item(EffectSpec),
    Skill(USkillKey),
}
