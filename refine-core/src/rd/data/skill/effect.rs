use std::ops::Range;

use crate::rd::REffectId;

pub(crate) struct RSkillEffect {
    pub(crate) effect_rid: REffectId,
    /// Whether the effect runs on an enabled skill which has no effect mode overrides.
    pub(crate) runs_by_default: bool,
    /// Effect's self-modifiers, as indices in skill's self-modifier storage.
    pub(crate) self_mods: Range<u32>,
    /// Effect's modifier templates, as indices in modifier template storage.
    pub(crate) rmod_templates: Range<u32>,
}
