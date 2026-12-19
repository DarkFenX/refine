use std::str::FromStr;

use crate::{
    OrderedPos, PValue, Value,
    ad::ACount,
    util::{ceil_f64_to_u32, round_f64_to_u32, trunc_f64_to_u32},
};

/// Count of something, e.g. of max locked targets of a ship.
///
/// Serialization notes: deserialization clamps out-of-range input instead of failing.
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Default, Debug, derive_more::Display)]
pub struct Count(u32);
impl Count {
    pub const fn from_u32(value: u32) -> Self {
        Self(value)
    }
    pub const fn from_u64_clamped(value: u64) -> Self {
        Self(value.saturating_cast())
    }
    pub const fn from_i64_clamped(value: i64) -> Self {
        Self(value.saturating_cast())
    }
    pub const fn from_usize_clamped(value: usize) -> Self {
        Self(value.saturating_cast())
    }
    pub const fn into_u32(self) -> u32 {
        self.0
    }
    pub const fn into_usize(self) -> usize {
        self.0 as usize
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Count {
    pub(crate) const MAX: Self = Self(u32::MAX);
    pub(crate) const ZERO: Self = Self(0);
    pub(crate) const ONE: Self = Self(1);
    pub(crate) const TWO: Self = Self(2);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Count {
    pub(crate) const fn from_f64_rounded(value: f64) -> Self {
        Self(round_f64_to_u32(value))
    }
    pub(crate) fn from_value_trunced(value: Value) -> Self {
        Self(trunc_f64_to_u32(value.into_f64()))
    }
    pub(crate) fn from_value_rounded(value: Value) -> Self {
        Self(round_f64_to_u32(value.into_f64()))
    }
    pub(crate) fn from_value_ceiled(value: Value) -> Self {
        Self(ceil_f64_to_u32(value.into_f64()))
    }
    pub(crate) fn from_pvalue_trunced(value: PValue) -> Self {
        Self(trunc_f64_to_u32(value.into_f64()))
    }
    pub(crate) fn from_pvalue_ceiled(value: PValue) -> Self {
        Self(ceil_f64_to_u32(value.into_f64()))
    }
    pub(crate) fn from_a_count(a_count: ACount) -> Self {
        Self(a_count.into_u32())
    }
    pub(crate) fn into_value(self) -> Value {
        Value::from_f64_unchecked(self.0 as f64)
    }
    pub(crate) const fn into_pvalue(self) -> PValue {
        PValue::from_f64_unchecked(self.0 as f64)
    }
    pub(crate) const fn into_ordered_pos(self) -> OrderedPos {
        OrderedPos::from_usize_clamped(self.0 as usize)
    }
}
impl From<Count> for u32 {
    fn from(v: Count) -> Self {
        v.0
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Iteration
////////////////////////////////////////////////////////////////////////////////////////////////////
impl std::iter::Step for Count {
    fn steps_between(start: &Self, end: &Self) -> (usize, Option<usize>) {
        u32::steps_between(&start.0, &end.0)
    }
    fn forward_checked(start: Self, count: usize) -> Option<Self> {
        u32::forward_checked(start.0, count).map(Self)
    }
    fn forward_overflowing(start: Self, count: usize) -> (Self, bool) {
        let (value, overflow) = u32::forward_overflowing(start.0, count);
        (Self(value), overflow)
    }
    fn backward_checked(start: Self, count: usize) -> Option<Self> {
        u32::backward_checked(start.0, count).map(Self)
    }
    fn backward_overflowing(start: Self, count: usize) -> (Self, bool) {
        let (value, overflow) = u32::backward_overflowing(start.0, count);
        (Self(value), overflow)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Mathematics
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Count {
    pub(crate) fn lcm_saturating(self, other: Self) -> Self {
        if self == Self::ZERO || other == Self::ZERO {
            return Self::ZERO;
        }
        let gcd = num_integer::gcd(self.0, other.0);
        match (self.0 / gcd).checked_mul(other.0) {
            Some(lcm) => Self(lcm),
            None => Self::MAX,
        }
    }
}

// Addition
impl std::ops::Add<Count> for Count {
    type Output = Count;
    fn add(self, rhs: Count) -> Self::Output {
        Count(self.0 + rhs.0)
    }
}
impl std::ops::AddAssign<Count> for Count {
    fn add_assign(&mut self, rhs: Count) {
        self.0 += rhs.0;
    }
}
// Subtraction
impl std::ops::Sub<Count> for Count {
    type Output = Count;
    fn sub(self, rhs: Count) -> Self::Output {
        Count::from_u32(self.0 - rhs.0)
    }
}
impl std::ops::SubAssign<Count> for Count {
    fn sub_assign(&mut self, rhs: Count) {
        self.0 -= rhs.0;
    }
}
// Multiplication
const impl std::ops::Mul<Count> for Count {
    type Output = Count;
    fn mul(self, rhs: Count) -> Self::Output {
        Count(self.0 * rhs.0)
    }
}
// Division
impl std::ops::Div<Count> for Count {
    type Output = Count;
    fn div(self, rhs: Count) -> Self::Output {
        Count(self.0 / rhs.0)
    }
}
// Remainder
impl std::ops::Rem<Count> for Count {
    type Output = Count;
    fn rem(self, rhs: Count) -> Self::Output {
        Count(self.0 % rhs.0)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FromStr for Count {
    type Err = CountParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(value) = i64::from_str(s) {
            return Ok(Self::from_i64_clamped(value));
        }
        let value = f64::from_str(s)?;
        if !value.is_finite() {
            return Err(CountParseError::NotFinite(value));
        }
        let value = Self::from_f64_rounded(value);
        Ok(value)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CountParseError {
    #[error(transparent)]
    InvalidNumber(#[from] std::num::ParseFloatError),
    #[error("value {0} is not finite")]
    NotFinite(f64),
}

#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer, Error, Visitor};

    use super::*;

    struct VisitorImpl;
    impl Visitor<'_> for VisitorImpl {
        type Value = Count;

        fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
            formatter.write_str("number with count")
        }

        fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
            Ok(Count::from_u64_clamped(v))
        }
        fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
            Ok(Count::from_i64_clamped(v))
        }
        fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
        where
            E: Error,
        {
            match v.is_finite() {
                true => Ok(Count::from_f64_rounded(v)),
                false => Err(Error::custom(CountParseError::NotFinite(v))),
            }
        }
    }

    impl<'de> Deserialize<'de> for Count {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            deserializer.deserialize_any(VisitorImpl)
        }
    }
}
