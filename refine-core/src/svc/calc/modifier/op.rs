use crate::{Value, ad};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum CalcOp {
    PreAssign,
    PreMul,
    PreDiv,
    Add,
    Sub,
    PostMul,
    PostMulImmune,
    PostDiv,
    PostPerc,
    PostPercImmune,
    PostAssign,
    ExtraAdd,
    ExtraMul,
}
impl CalcOp {
    pub(in crate::svc::calc) fn is_additive(self) -> bool {
        matches!(self, Self::Add | Self::Sub | Self::ExtraAdd)
    }
    pub(in crate::svc::calc) fn is_multiplicative(self) -> bool {
        matches!(
            self,
            Self::PreMul
                | Self::PreDiv
                | Self::PostMul
                | Self::PostMulImmune
                | Self::PostDiv
                | Self::PostPerc
                | Self::PostPercImmune
                | Self::ExtraMul
        )
    }
    /// Returns strength which leaves the modified value as it is, if there is any.
    pub(in crate::svc::calc) fn get_neutral_value(self) -> Option<Value> {
        match self {
            Self::PreMul | Self::PreDiv | Self::PostMul | Self::PostMulImmune | Self::PostDiv | Self::ExtraMul => {
                Some(Value::ONE)
            }
            Self::Add | Self::Sub | Self::PostPerc | Self::PostPercImmune | Self::ExtraAdd => Some(Value::ZERO),
            Self::PreAssign | Self::PostAssign => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl CalcOp {
    pub(in crate::svc::calc) fn from_a_op(a_op: ad::AOp) -> Self {
        match a_op {
            ad::AOp::PreAssign => Self::PreAssign,
            ad::AOp::PreMul => Self::PreMul,
            ad::AOp::PreDiv => Self::PreDiv,
            ad::AOp::Add => Self::Add,
            ad::AOp::Sub => Self::Sub,
            ad::AOp::PostMul => Self::PostMul,
            ad::AOp::PostMulImmune => Self::PostMulImmune,
            ad::AOp::PostDiv => Self::PostDiv,
            ad::AOp::PostPerc => Self::PostPerc,
            ad::AOp::PostPercImmune => Self::PostPercImmune,
            ad::AOp::PostAssign => Self::PostAssign,
        }
    }
}
