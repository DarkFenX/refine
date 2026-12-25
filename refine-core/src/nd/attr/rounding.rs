use crate::Value;

/// Defines how attributes with limited precision are rounded.
#[derive(Copy, Clone)]
pub(crate) struct NAttrRounding {
    /// Count of digits after decimal dot.
    pub(crate) digits: i32,
    pub(crate) mode: NAttrRoundingMode,
}
impl NAttrRounding {
    pub(crate) fn round(self, value: Value) -> Value {
        match self.mode {
            NAttrRoundingMode::HalfDown => value.rounded_half_down(self.digits),
            NAttrRoundingMode::HalfUp => value.rounded_half_up(self.digits),
        }
    }
}

#[derive(Copy, Clone)]
pub(crate) enum NAttrRoundingMode {
    HalfDown,
    HalfUp,
}
