use crate::stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions};

/// Raw DPS stat options to use when running the optimization.
#[derive(Copy, Clone)]
pub struct OptDmgStatOptions {
    pub(super) item_kinds: StatDmgItemKinds = StatDmgItemKinds::default(),
    pub(super) time_options: StatTimeOptions = StatTimeOptions::default(),
    pub(super) crit_options: StatCritOptions = StatCritOptions::default(),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for OptDmgStatOptions {
    fn default() -> Self {
        Self { .. }
    }
}
impl OptDmgStatOptions {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_item_kinds(mut self, item_kinds: StatDmgItemKinds) -> Self {
        self.item_kinds = item_kinds;
        self
    }
    pub const fn with_time_options(mut self, time_options: StatTimeOptions) -> Self {
        self.time_options = time_options;
        self
    }
    pub const fn with_crit_options(mut self, crit_options: StatCritOptions) -> Self {
        self.crit_options = crit_options;
        self
    }
}
