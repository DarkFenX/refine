use crate::{ItemId, SkillLevel};

#[derive(Copy, Clone)]
pub(crate) struct UFitSkill {
    pub(crate) item_id: ItemId,
    pub(crate) level: SkillLevel,
    pub(crate) enabled: bool,
    /// Overrides themselves are stored separately on type which stores skills; this flag stores if
    /// skill has overrides for current data source (inactive overrides do not count).
    pub(crate) has_emo_for_current_src: bool,
}
impl UFitSkill {
    /// Check if skill is in its "usual" configuration.
    #[inline]
    pub(crate) fn is_plain(&self) -> bool {
        self.enabled && !self.has_emo_for_current_src
    }
}
