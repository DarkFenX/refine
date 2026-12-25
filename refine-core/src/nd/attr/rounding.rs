use crate::Value;

/// Defines how attributes with limited precision are rounded.
#[derive(Copy, Clone)]
pub(crate) struct NAttrRounding {
    /// Count of digits after decimal dot.
    pub(crate) digits: i32,
    pub(crate) mode_default: NAttrRoundingMode,
    /// Mode which gives the value which is worse for a fit.
    pub(crate) mode_pessimistic: NAttrRoundingMode,
}
impl NAttrRounding {
    pub(crate) fn round_default(self, value: Value) -> Value {
        self.mode_default.round(value, self.digits)
    }
    pub(crate) fn round_pessimistic(self, value: Value) -> Value {
        self.mode_pessimistic.round(value, self.digits)
    }
}

#[derive(Copy, Clone)]
pub(crate) enum NAttrRoundingMode {
    HalfDown,
    HalfUp,
}
impl NAttrRoundingMode {
    fn round(self, value: Value, digits: i32) -> Value {
        match self {
            Self::HalfDown => value.rounded_half_down(digits),
            Self::HalfUp => value.rounded_half_up(digits),
        }
    }
}
