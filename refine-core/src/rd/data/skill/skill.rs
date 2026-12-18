use std::ops::Range;

use crate::rd::{RSkillEffect, RSkillSelfMod};

/// Calculation data of an item type detected as a skill.
///
/// This struct carries self-modifiers, and most of other data is stored in the template storage,
/// with the struct containing only references to it.
pub(crate) struct RSkill {
    /// Only effects which have modifiers of either kind.
    pub(crate) effects: Box<[RSkillEffect]>,
    /// Modifiers of own attributes, grouped by effect.
    pub(crate) self_mods: Box<[RSkillSelfMod]>,
    /// Range of strength tables of the skill's modifier templates.
    pub(crate) rmod_strs: Range<u32>,
}
