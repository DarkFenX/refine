use crate::rd::{RSkillEffect, RSkillId, RSkillSelfMod};

/// Calculation data of an item type detected as a skill.
///
/// This struct carries self-modifiers, and most of other data is stored in the template storage,
/// with the struct containing only references to it.
pub(crate) struct RSkill {
    pub(crate) rid: RSkillId,
    /// Only effects which have modifiers of either kind.
    pub(crate) effects: Box<[RSkillEffect]>,
    /// Modifiers of own attributes, grouped by effect.
    pub(crate) self_mods: Box<[RSkillSelfMod]>,
}
