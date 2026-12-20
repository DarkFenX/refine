use crate::{
    Count, ItemId, PValue,
    stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions},
};

#[derive(Copy, Clone)]
pub struct OptDmgOptions {
    pub(super) slot_limit: Option<Count> = None,
    pub(super) budget: PValue = PValue::ZERO,
    pub(super) item_kinds: StatDmgItemKinds = StatDmgItemKinds::default(),
    pub(super) time_options: StatTimeOptions = StatTimeOptions::default(),
    pub(super) crit_options: StatCritOptions = StatCritOptions::default(),
    pub(super) projectee_item_id: Option<ItemId> = None,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for OptDmgOptions {
    fn default() -> Self {
        Self { .. }
    }
}
impl OptDmgOptions {
    pub const fn new() -> Self {
        Self::default()
    }
    /// By default, all spare low slots are attempted to be filled. If you prefer to fill lower
    /// count of slots, specify it here.
    pub const fn with_slot_limit(mut self, slot_limit: Count) -> Self {
        self.slot_limit = Some(slot_limit);
        self
    }
    /// Budget limit in some units (e.g. ISK) for all the tried damage modules.
    pub const fn with_budget(mut self, budget: PValue) -> Self {
        self.budget = budget;
        self
    }
    /// Damage dealing items to consider when optimizing for damage.
    pub const fn with_item_kinds(mut self, item_kinds: StatDmgItemKinds) -> Self {
        self.item_kinds = item_kinds;
        self
    }
    /// Time options to use when fetching damage stats.
    pub const fn with_time_options(mut self, time_options: StatTimeOptions) -> Self {
        self.time_options = time_options;
        self
    }
    /// Crit options to use when fetching damage stats.
    pub const fn with_crit_options(mut self, crit_options: StatCritOptions) -> Self {
        self.crit_options = crit_options;
        self
    }
    /// Which target to project damage to when fetching damage stats.
    pub const fn with_projectee_item_id(mut self, projectee_item_id: Option<ItemId>) -> Self {
        self.projectee_item_id = projectee_item_id;
        self
    }
}
