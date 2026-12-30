/// EVE rounds use and output of CPU and powergrid. Sometimes the same fit can show either of two
/// values, e.g. 1359.87 or 1359.88. This enum controls which one is used when refine thinks that it
/// can be either, depending on luck or other normally irrelevant factors.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum StatRounding {
    /// The one which is better for a fit (higher output, lower use).
    Optimistic,
    /// The one which is worse for a fit (lower output, higher use).
    Pessimistic,
}
const impl Default for StatRounding {
    fn default() -> Self {
        Self::Optimistic
    }
}
