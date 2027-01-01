use crate::stats::StatCtlAffectors;

#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Copy, Clone)]
pub struct StatOptionAlignTime {
    #[cfg_attr(feature = "serde", serde(default))]
    pub(in crate::stats) increasers: StatCtlAffectors = StatCtlAffectors::Unmodified,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for StatOptionAlignTime {
    fn default() -> Self {
        Self { .. }
    }
}
impl StatOptionAlignTime {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_increasers(mut self, increasers: StatCtlAffectors) -> Self {
        self.increasers = increasers;
        self
    }
}
