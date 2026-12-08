#[cfg(feature = "dev")]
pub(crate) use option::StatCapDeltaNosfsOptionsInt;
pub(crate) use option::StatCapDeltaSrcKindsInt;
pub use option::{StatCapDeltaNosfs, StatCapDeltaRegen, StatCapDeltaSrcKinds};

mod getter;
mod option;
