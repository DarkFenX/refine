use crate::Value;

/// Defines how attributes with limited precision are rounded.
#[derive(Copy, Clone)]
pub(crate) struct NAttrRounding {
    /// Count of digits after decimal dot.
    pub(crate) digits: i32,
    /// Mode which gives the value which is better for a fit; pessimistic mode is the opposite one.
    pub(crate) mode_optimistic: NAttrRoundingMode,
}
impl NAttrRounding {
    pub(crate) fn round_optimistic(self, value: Value) -> Value {
        self.mode_optimistic.round(value, self.digits)
    }
    pub(crate) fn round_pessimistic(self, value: Value) -> Value {
        self.mode_optimistic.opposite().round(value, self.digits)
    }
}

#[derive(Copy, Clone)]
pub(crate) enum NAttrRoundingMode {
    HalfDown,
    HalfUp,
}
impl NAttrRoundingMode {
    fn opposite(self) -> Self {
        match self {
            Self::HalfDown => Self::HalfUp,
            Self::HalfUp => Self::HalfDown,
        }
    }
    fn round(self, value: Value, digits: i32) -> Value {
        match self {
            Self::HalfDown => value.rounded_half_down(digits),
            Self::HalfUp => value.rounded_half_up(digits),
        }
    }
}
