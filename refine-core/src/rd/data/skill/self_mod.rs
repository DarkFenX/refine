use crate::{
    ad::AOp,
    rd::{RAttrId, REffectModStrength},
};

/// Modifier of a skill, which targets attribute on the same skill.
pub(crate) struct RSkillSelfMod {
    pub(crate) strength: REffectModStrength,
    pub(crate) op: AOp,
    pub(crate) affectee_attr_rid: RAttrId,
}
