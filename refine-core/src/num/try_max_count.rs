use std::{mem::transmute, pat::pattern_type};

use crate::Count;

const MIN_RAW: u16 = 1;
const MAX_RAW: u16 = 5000;
type Range = pattern_type!(u16 is MIN_RAW..=MAX_RAW);

/// Max count of items of one type a fit is tried with, within `[1, 5000]` range.
///
/// Serialization notes: deserialization clamps out-of-range input instead of failing.
#[derive(Copy, Clone)]
pub struct TryMaxCount(Range);
impl TryMaxCount {
    pub const fn from_u32_checked(count: u32) -> Result<Self, TryMaxCountError> {
        match count >= Self::MIN.into_u32() && count <= Self::MAX.into_u32() {
            true => Ok(Self::from_u16(count as u16)),
            false => Err(TryMaxCountError { count }),
        }
    }
    pub const fn from_u32_clamped(count: u32) -> Self {
        Self::from_u16(count.clamp(Self::MIN.into_u32(), Self::MAX.into_u32()) as u16)
    }
    pub const fn from_u64_clamped(count: u64) -> Self {
        Self::from_u16(count.clamp(Self::MIN.into_u32() as u64, Self::MAX.into_u32() as u64) as u16)
    }
    pub const fn from_i64_clamped(count: i64) -> Self {
        Self::from_u16(count.clamp(Self::MIN.into_u32() as i64, Self::MAX.into_u32() as i64) as u16)
    }
    pub const fn into_u32(self) -> u32 {
        self.into_u16() as u32
    }
}

#[derive(Debug, thiserror::Error)]
#[error(
    "try max count {count} is out of allowed range [{}, {}]",
    TryMaxCount::MIN,
    TryMaxCount::MAX
)]
pub struct TryMaxCountError {
    pub count: u32,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl TryMaxCount {
    pub const DEFAULT: Self = Self::from_u16(MIN_RAW);
    pub const MIN: Self = Self::from_u16(MIN_RAW);
    pub const MAX: Self = Self::from_u16(MAX_RAW);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl TryMaxCount {
    const fn from_u16(count: u16) -> Self {
        assert!(count >= MIN_RAW && count <= MAX_RAW);
        // SAFETY: just checked that the count is in range
        Self(unsafe { transmute::<u16, Range>(count) })
    }
    const fn into_u16(self) -> u16 {
        // SAFETY: any value in range can be represented by base type
        unsafe { transmute::<Range, u16>(self.0) }
    }
    #[cfg(feature = "serde")]
    fn from_f64_rounded(count: f64) -> Self {
        Self::from_u16(
            count
                .clamp(Self::MIN.into_u32() as f64, Self::MAX.into_u32() as f64)
                .round() as u16,
        )
    }
    pub(crate) const fn into_count(self) -> Count {
        Count::from_u32(self.into_u32())
    }
}
impl From<TryMaxCount> for u32 {
    fn from(v: TryMaxCount) -> Self {
        v.into_u32()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Misc
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for TryMaxCount {
    fn default() -> Self {
        Self::DEFAULT
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
impl std::fmt::Display for TryMaxCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.into_u32(), f)
    }
}

#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer, Error, Unexpected, Visitor};

    use super::*;

    struct VisitorImpl;
    impl Visitor<'_> for VisitorImpl {
        type Value = TryMaxCount;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("number with try max count")
        }

        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
            Ok(TryMaxCount::from_u64_clamped(v))
        }
        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
            Ok(TryMaxCount::from_i64_clamped(v))
        }
        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
        where
            E: Error,
        {
            match v.is_finite() {
                true => Ok(TryMaxCount::from_f64_rounded(v)),
                false => Err(Error::invalid_value(Unexpected::Float(v), &self)),
            }
        }
    }

    impl<'de> Deserialize<'de> for TryMaxCount {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_any(VisitorImpl)
        }
    }
}
