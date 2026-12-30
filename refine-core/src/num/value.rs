use std::str::FromStr;

use ordered_float::OrderedFloat;

use crate::{
    PValue,
    ad::AValue,
    def::AU,
    util::{
        FLOAT_TOLERANCE, approx_eq, approx_le, round, round_exact, round_half_down, round_half_up, sig_round,
        sum_pai_owned, sum_pai_ref,
    },
};

/// Float value.
///
/// Unlike regular float types, is totally ordered and hashable.
///
/// Serialization notes: deserialization clamps out-of-range input instead of failing.
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Copy, Clone, Default, Debug, derive_more::Display)]
pub struct Value(f64);
impl Value {
    pub const fn from_f64_checked(v: f64) -> Result<Self, ValueError> {
        match v >= Self::MIN.0 && v <= Self::MAX.0 {
            true => Ok(Self(v)),
            false => Err(ValueError { value: v }),
        }
    }
    pub const fn from_f64_clamped(v: f64) -> Self {
        match v.is_nan() {
            true => Self::DEFAULT,
            false => Self(v.clamp(Self::MIN.0, Self::MAX.0)),
        }
    }
    pub const fn into_f64(self) -> f64 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[error("value {value} is out of allowed range [{:e}, {:e}]", Value::MIN.0, Value::MAX.0)]
pub struct ValueError {
    pub value: f64,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Value {
    pub const DEFAULT: Self = Self(0.0);
    pub const MIN: Self = Self(f64::MIN);
    pub const MAX: Self = Self(f64::MAX);
    pub(crate) const ZERO: Self = Self(0.0);
    pub(crate) const ONE: Self = Self(1.0);
    pub(crate) const TWO: Self = Self(2.0);
    pub(crate) const HUNDRED: Self = Self(100.0);
    pub(crate) const THOUSAND: Self = Self(1000.0);
    pub(crate) const FLOAT_TOLERANCE: Self = Self(FLOAT_TOLERANCE);
    pub(crate) const AU: Self = Self(AU);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Value {
    pub(crate) const fn from_f64_unchecked(v: f64) -> Self {
        Self(v)
    }
    pub(crate) fn from_a_value(a_value: AValue) -> Self {
        Self(a_value.into_f64())
    }
    pub(crate) fn from_pvalue(pvalue: PValue) -> Self {
        Self(pvalue.into_f64())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Ordering/equality/hash - those are implemented manually using conversion of values into ordered
// floats. It'd be much easier to put ordered float into struct instead, but it screws ability to
// use constants in pattern matching arms.
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Eq for Value {}
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        OrderedFloat(self.0).eq(&OrderedFloat(other.0))
    }
}
impl std::marker::StructuralPartialEq for Value {}

impl Ord for Value {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.0.partial_cmp(&other.0) {
            Some(ordering) => ordering,
            // The same order as the one of ordered floats, NaN is higher than anything else
            None => self.0.is_nan().cmp(&other.0.is_nan()),
        }
    }
}
impl PartialOrd for Value {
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

impl std::hash::Hash for Value {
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
impl Value {
    pub(crate) fn is_sign_negative(self) -> bool {
        self.0.is_sign_negative()
    }
    pub(crate) fn abs(self) -> PValue {
        PValue::from_f64_unchecked(self.0.abs())
    }
    pub(crate) fn exp(self) -> PValue {
        PValue::from_f64_unchecked(self.0.exp())
    }
    pub(crate) fn exp2(self) -> PValue {
        PValue::from_f64_unchecked(self.0.exp2())
    }
    pub(crate) fn log(self, base: Self) -> Self {
        Self(self.0.log(base.0))
    }
    pub(crate) fn powi(self, n: i32) -> Self {
        Self(self.0.powi(n))
    }
    pub(crate) fn pow2(self) -> PValue {
        PValue::from_f64_unchecked(self.0.powi(2))
    }
    pub(crate) fn sqrt(self) -> Self {
        Self(self.0.sqrt())
    }
    pub(crate) fn sig_rounded(self, digits: u32) -> Self {
        Self(sig_round(self.0, digits))
    }
    pub(crate) fn rounded_to_digits(self, digits: i32) -> Self {
        Self(round(self.0, digits))
    }
    pub(crate) fn rounded_half_down(self, digits: i32) -> Self {
        Self(round_half_down(self.0, digits))
    }
    pub(crate) fn rounded_half_up(self, digits: i32) -> Self {
        Self(round_half_up(self.0, digits))
    }
    pub(crate) fn rounded_exact(self, digits: i32) -> Self {
        Self(round_exact(self.0, digits))
    }
    pub(crate) fn is_finite(self) -> bool {
        self.0.is_finite()
    }
    pub(crate) fn approx_eq(self, expected: Self, rel_tol: PValue, abs_tol: PValue) -> bool {
        approx_eq(self.0, expected.0, rel_tol.into_f64(), abs_tol.into_f64())
    }
    pub(crate) fn approx_le(self, limit: Self) -> bool {
        approx_le(self.0, limit.0, FLOAT_TOLERANCE, FLOAT_TOLERANCE)
    }
    pub(crate) fn mul_add(self, a: Self, b: Self) -> Self {
        Self(self.0.mul_add(a.0, b.0))
    }
    pub(crate) fn perc_change_to_mult(self) -> Self {
        Self((100.0 + self.0) / 100.0)
    }
    // Lib-specific function, moved here since there is no better place for it
    pub(crate) fn is_flag_set(self) -> bool {
        self.abs() > PValue::FLOAT_TOLERANCE
    }
}
impl std::ops::Neg for Value {
    type Output = Value;
    fn neg(self) -> Self::Output {
        Value(-self.0)
    }
}
// Addition
impl std::ops::Add<Value> for Value {
    type Output = Value;
    fn add(self, rhs: Value) -> Self::Output {
        Value(self.0 + rhs.0)
    }
}
impl std::ops::AddAssign<Value> for Value {
    fn add_assign(&mut self, rhs: Value) {
        self.0 += rhs.0;
    }
}
impl std::ops::AddAssign<PValue> for Value {
    fn add_assign(&mut self, rhs: PValue) {
        self.0 += rhs.into_f64();
    }
}
// Subtraction
impl std::ops::Sub<Value> for Value {
    type Output = Value;
    fn sub(self, rhs: Value) -> Self::Output {
        Value(self.0 - rhs.0)
    }
}
impl std::ops::Sub<PValue> for Value {
    type Output = Value;
    fn sub(self, rhs: PValue) -> Self::Output {
        Value(self.0 - rhs.into_f64())
    }
}
impl std::ops::SubAssign<Value> for Value {
    fn sub_assign(&mut self, rhs: Value) {
        self.0 -= rhs.0;
    }
}
impl std::ops::SubAssign<PValue> for Value {
    fn sub_assign(&mut self, rhs: PValue) {
        self.0 -= rhs.into_f64();
    }
}
// Multiplication
impl std::ops::Mul<Value> for Value {
    type Output = Value;
    fn mul(self, rhs: Value) -> Self::Output {
        Value(self.0 * rhs.0)
    }
}
impl std::ops::Mul<PValue> for Value {
    type Output = Value;
    fn mul(self, rhs: PValue) -> Self::Output {
        Value(self.0 * rhs.into_f64())
    }
}
impl std::ops::MulAssign<Value> for Value {
    fn mul_assign(&mut self, rhs: Value) {
        self.0 *= rhs.0;
    }
}
impl std::ops::MulAssign<PValue> for Value {
    fn mul_assign(&mut self, rhs: PValue) {
        self.0 *= rhs.into_f64();
    }
}
// Division
impl std::ops::Div<Value> for Value {
    type Output = Value;
    fn div(self, rhs: Value) -> Self::Output {
        Value(self.0 / rhs.0)
    }
}
impl std::ops::Div<PValue> for Value {
    type Output = Value;
    fn div(self, rhs: PValue) -> Self::Output {
        Value(self.0 / rhs.into_f64())
    }
}
impl std::ops::DivAssign<Value> for Value {
    fn div_assign(&mut self, rhs: Value) {
        self.0 /= rhs.0;
    }
}
// Sum
impl std::iter::Sum<Value> for Value {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = Value>,
    {
        Value(sum_pai_owned(iter.map(|v| v.0)))
    }
}
impl<'a> std::iter::Sum<&'a Value> for Value {
    fn sum<I>(iter: I) -> Self
    where
        I: Iterator<Item = &'a Value>,
    {
        Value(sum_pai_ref(iter.map(|v| &v.0)))
    }
}
// Product
impl std::iter::Product<Value> for Value {
    fn product<I>(iter: I) -> Self
    where
        I: Iterator<Item = Value>,
    {
        Value(iter.map(|v| v.0).product())
    }
}
impl<'a> std::iter::Product<&'a Value> for Value {
    fn product<I>(iter: I) -> Self
    where
        I: Iterator<Item = &'a Value>,
    {
        Value(iter.map(|v| v.0).product())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FromStr for Value {
    type Err = ValueParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = f64::from_str(s)?;
        let value = Self::from_f64_clamped(value);
        Ok(value)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ValueParseError {
    #[error(transparent)]
    InvalidFloat(#[from] std::num::ParseFloatError),
}

#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer};

    use super::*;

    impl<'de> Deserialize<'de> for Value {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            f64::deserialize(deserializer).map(Value::from_f64_clamped)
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

    impl Value {
        pub(crate) fn consistency_check(&self) -> DebugResult {
            match self.0.is_finite() {
                true => Ok(()),
                false => Err(Default::default()),
            }
        }
    }
}
