use std::str::FromStr;

use ordered_float::OrderedFloat;

use crate::{
    Count, UnitInterval, Value,
    ad::AValue,
    def::{SERVER_TICK_HZ, SERVER_TICK_S},
    util::{FLOAT_TOLERANCE, approx_le, ceil_tick, ceil_unerr, floor_tick, floor_unerr, sig_round, sum_pai_owned},
};

/// Positive float value.
///
/// Restricted to zero and above - used where a negative result is meaningless, e.g. for durations,
/// distances and damage amounts. Can contain -0.0 as a value, even if the library attempts to
/// prevent it from happening.
///
/// Serialization notes: deserialization clamps out-of-range input instead of failing.
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Copy, Clone, Default, Debug, derive_more::Display)]
pub struct PValue(f64);
impl PValue {
    pub const fn from_f64_checked(v: f64) -> Result<Self, PValueError> {
        // -0.0 passes the check intentionally
        match v >= Self::MIN.0 && v <= Self::MAX.0 {
            true => Ok(Self(v)),
            false => Err(PValueError { value: v }),
        }
    }
    pub const fn from_f64_clamped(v: f64) -> Self {
        match v.is_nan() {
            true => Self::DEFAULT,
            false => Self(v.max(Self::MIN.0).min(Self::MAX.0)),
        }
    }
    pub const fn into_f64(self) -> f64 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[error("value {value} is out of allowed range [{}, {:e}]", PValue::MIN, PValue::MAX.0)]
pub struct PValueError {
    pub value: f64,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl PValue {
    pub const DEFAULT: Self = Self(0.0);
    pub const MIN: Self = Self(0.0);
    pub const MAX: Self = Self(f64::MAX);
    pub(crate) const ZERO: Self = Self(0.0);
    pub(crate) const ONE: Self = Self(1.0);
    pub(crate) const TEN: Self = Self(10.0);
    pub(crate) const MILLION: Self = Self(1000000.0);
    pub(crate) const FLOAT_TOLERANCE: Self = Self::from_finite_f64_clamped(FLOAT_TOLERANCE);
    pub(crate) const SERVER_TICK_HZ: Self = Self::from_finite_f64_clamped(SERVER_TICK_HZ as f64);
    pub(crate) const SERVER_TICK_S: Self = Self::from_finite_f64_clamped(SERVER_TICK_S);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl PValue {
    pub(crate) const fn from_finite_f64_clamped(v: f64) -> Self {
        // Finite values never exceed MAX
        Self(v.max(Self::MIN.0))
    }
    pub(crate) const fn from_f64_unchecked(v: f64) -> Self {
        Self(v)
    }
    pub(crate) fn from_usize(v: usize) -> PValue {
        Self(v as f64)
    }
    pub(crate) fn from_finite_a_value_clamped(value: AValue) -> Self {
        Self::from_finite_f64_clamped(value.into_f64())
    }
    pub(crate) fn from_finite_value_clamped(value: Value) -> Self {
        Self::from_finite_f64_clamped(value.into_f64())
    }
    pub(crate) fn from_value_unchecked(value: Value) -> Self {
        Self::from_f64_unchecked(value.into_f64())
    }
    pub(crate) fn into_value(self) -> Value {
        Value::from_f64_unchecked(self.0)
    }
}
impl From<PValue> for f64 {
    fn from(v: PValue) -> Self {
        v.0
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Ordering/equality - those are implemented manually using conversion of values into ordered
// floats. It'd be much easier to put ordered float into struct instead, but it screws ability to
// use constants in pattern matching arms.
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Eq for PValue {}
impl PartialEq for PValue {
    fn eq(&self, other: &Self) -> bool {
        OrderedFloat(self.0).eq(&OrderedFloat(other.0))
    }
}
impl std::marker::StructuralPartialEq for PValue {}

impl Ord for PValue {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.0.partial_cmp(&other.0) {
            Some(ordering) => ordering,
            // The same order as the one of ordered floats, NaN is higher than anything else
            None => self.0.is_nan().cmp(&other.0.is_nan()),
        }
    }
}
impl PartialOrd for PValue {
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

impl std::hash::Hash for PValue {
    fn hash<H>(&self, state: &mut H)
    where
        H: std::hash::Hasher,
    {
        OrderedFloat(self.0).hash(state);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Mathematics
////////////////////////////////////////////////////////////////////////////////////////////////////
impl PValue {
    pub(crate) fn max_value(self, other: Value) -> Self {
        Self(self.0.max(other.into_f64()))
    }
    pub(crate) fn powi(self, n: i32) -> Self {
        Self(self.0.powi(n))
    }
    pub(crate) fn pow_count(self, n: Count) -> Self {
        Self(self.0.powi(n.into_u32().saturating_cast()))
    }
    pub(crate) fn pow_pvalue(self, n: Self) -> Self {
        Self(self.0.powf(n.into_f64()))
    }
    pub(crate) fn ln(self) -> Value {
        Value::from_f64_unchecked(self.0.ln())
    }
    pub(crate) fn sqrt(self) -> Self {
        Self(self.0.sqrt())
    }
    pub(crate) fn mul_add(self, a: Self, b: Self) -> Self {
        Self(self.0.mul_add(a.0, b.0))
    }
    pub(crate) fn approx_le(self, limit: Self) -> bool {
        approx_le(self.0, limit.0, FLOAT_TOLERANCE, FLOAT_TOLERANCE)
    }
    pub(crate) fn is_nan(self) -> bool {
        self.0.is_nan()
    }
    pub(crate) fn is_finite(self) -> bool {
        self.0.is_finite()
    }
    pub(crate) fn sig_rounded(self, digits: u32) -> Self {
        Self(sig_round(self.0, digits))
    }
    pub(crate) fn fract(self) -> Self {
        Self(self.0.fract())
    }
    pub(crate) fn floor_unerr(self) -> Self {
        Self(floor_unerr(self.0))
    }
    pub(crate) fn ceil_unerr(self) -> Self {
        Self(ceil_unerr(self.0))
    }
    // Tick-specific math
    pub(crate) fn floor_tick(self) -> PValue {
        PValue(floor_tick(self.0))
    }
    pub(crate) fn ceil_tick(self) -> PValue {
        PValue(ceil_tick(self.0))
    }
}
impl std::ops::Neg for PValue {
    type Output = Value;
    fn neg(self) -> Self::Output {
        Value::from_f64_unchecked(-self.0)
    }
}
// Addition
impl std::ops::Add<PValue> for PValue {
    type Output = PValue;
    fn add(self, rhs: PValue) -> Self::Output {
        PValue(self.0 + rhs.0)
    }
}
impl std::ops::AddAssign<PValue> for PValue {
    fn add_assign(&mut self, rhs: PValue) {
        self.0 += rhs.0;
    }
}
// Subtraction
impl std::ops::Sub<PValue> for PValue {
    type Output = Value;
    fn sub(self, rhs: Self) -> Self::Output {
        Value::from_f64_unchecked(self.0 - rhs.0)
    }
}
// Multiplication
impl std::ops::Mul<PValue> for PValue {
    type Output = PValue;
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0)
    }
}
impl std::ops::Mul<Value> for PValue {
    type Output = Value;
    fn mul(self, rhs: Value) -> Self::Output {
        Value::from_f64_unchecked(self.0 * rhs.into_f64())
    }
}
impl std::ops::MulAssign<PValue> for PValue {
    fn mul_assign(&mut self, rhs: Self) {
        self.0 *= rhs.0;
    }
}
impl std::ops::MulAssign<UnitInterval> for PValue {
    fn mul_assign(&mut self, rhs: UnitInterval) {
        self.0 *= rhs.into_f64();
    }
}
// Division
const impl std::ops::Div<PValue> for PValue {
    type Output = PValue;
    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0)
    }
}
impl std::ops::Div<Value> for PValue {
    type Output = Value;
    fn div(self, rhs: Value) -> Self::Output {
        Value::from_f64_unchecked(self.0 / rhs.into_f64())
    }
}
// Remainder
impl std::ops::Rem<PValue> for PValue {
    type Output = PValue;
    fn rem(self, rhs: Self) -> Self::Output {
        Self(self.0 % rhs.0)
    }
}
// Sum
impl std::iter::Sum<PValue> for PValue {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = PValue>,
    {
        PValue(sum_pai_owned(iter.map(|v| v.0)))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FromStr for PValue {
    type Err = PValueParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = f64::from_str(s)?;
        let value = Self::from_f64_clamped(value);
        Ok(value)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PValueParseError {
    #[error(transparent)]
    InvalidFloat(#[from] std::num::ParseFloatError),
}

#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer};

    use super::*;

    impl<'de> Deserialize<'de> for PValue {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            f64::deserialize(deserializer).map(PValue::from_f64_clamped)
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::dbg::DebugResult;

    impl PValue {
        pub(crate) fn consistency_check(&self) -> DebugResult {
            match self.0.is_finite() && self.0 >= 0.0 {
                true => Ok(()),
                false => Err(Default::default()),
            }
        }
    }
}
