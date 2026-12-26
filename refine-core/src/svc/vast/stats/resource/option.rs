/// EVE rounds use and output of CPU and powergrid, and halves (e.g. 10.395) can go either way. This
/// setting controls how they are rounded.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum StatRounding {
    /// Halves are rounded in favor of a fit (output up, usage down).
    Optimistic,
    /// Halves are rounded against a fit (output down, usage up).
    Pessimistic,
}
const impl Default for StatRounding {
    fn default() -> Self {
        Self::Optimistic
    }
}
