use crate::stats::StatRounding;

#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Copy, Clone)]
pub struct StatOptionRounding {
    #[cfg_attr(feature = "serde", serde(default))]
    pub(in crate::stats) rounding: StatRounding = StatRounding::default(),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for StatOptionRounding {
    fn default() -> Self {
        Self { .. }
    }
}
impl StatOptionRounding {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_rounding(mut self, rounding: StatRounding) -> Self {
        self.rounding = rounding;
        self
    }
}
