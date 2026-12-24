use ordered_float::OrderedFloat;

use crate::Value;

/// Security status of a fit's pilot, within `[-10, 5]` range.
///
/// Serialization notes: deserialization clamps out-of-range input instead of failing.
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Copy, Clone, Debug, derive_more::Display)]
pub struct FitSecStatus(f64);
impl FitSecStatus {
    pub const fn from_f64_checked(sec_status: f64) -> Result<Self, FitSecStatusError> {
        match sec_status >= Self::MIN.0 && sec_status <= Self::MAX.0 {
            true => Ok(Self(sec_status)),
            false => Err(FitSecStatusError { sec_status }),
        }
    }
    pub const fn from_f64_clamped(sec_status: f64) -> Self {
        match sec_status.is_nan() {
            true => Self::DEFAULT,
            false => Self(sec_status.clamp(Self::MIN.0, Self::MAX.0)),
        }
    }
    pub const fn into_f64(self) -> f64 {
        self.0
    }
}
const impl Default for FitSecStatus {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Debug, thiserror::Error)]
#[error(
    "sec status {sec_status} is out of allowed range [{}, {}]",
    FitSecStatus::MIN,
    FitSecStatus::MAX
)]
pub struct FitSecStatusError {
    pub sec_status: f64,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitSecStatus {
    pub const DEFAULT: Self = Self(0.0);
    pub const MIN: Self = Self(-10.0);
    pub const MAX: Self = Self(5.0);
    pub const ZERO: Self = Self(0.0);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitSecStatus {
    pub(crate) fn into_value(self) -> Value {
        Value::from_f64_unchecked(self.0)
    }
}
impl From<FitSecStatus> for f64 {
    fn from(v: FitSecStatus) -> Self {
        v.0
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Ordering/equality - those are implemented manually using conversion of values into ordered
// floats. It'd be much easier to put ordered float into struct instead, but it screws ability to
// use constants in pattern matching arms.
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Eq for FitSecStatus {}
impl PartialEq for FitSecStatus {
    fn eq(&self, other: &Self) -> bool {
        OrderedFloat(self.0).eq(&OrderedFloat(other.0))
    }
}

impl Ord for FitSecStatus {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.0.partial_cmp(&other.0) {
            Some(ordering) => ordering,
            // The same order as the one of ordered floats, NaN is higher than anything else
            None => self.0.is_nan().cmp(&other.0.is_nan()),
        }
    }
}
impl PartialOrd for FitSecStatus {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
    // Default impls go through full three-way comparison, which is slower
    fn lt(&self, other: &Self) -> bool {
        OrderedFloat(self.0).lt(&OrderedFloat(other.0))
    }
    fn le(&self, other: &Self) -> bool {
        OrderedFloat(self.0).le(&OrderedFloat(other.0))
    }
    fn gt(&self, other: &Self) -> bool {
        OrderedFloat(self.0).gt(&OrderedFloat(other.0))
    }
    fn ge(&self, other: &Self) -> bool {
        OrderedFloat(self.0).ge(&OrderedFloat(other.0))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer};

    use super::*;

    impl<'de> Deserialize<'de> for FitSecStatus {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            f64::deserialize(deserializer).map(FitSecStatus::from_f64_clamped)
        }
    }
}
