use crate::{Value, ad};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum CalcOp {
    L1PreAssign,
    L1PreMul,
    L1PreDiv,
    L1Add,
    L1Sub,
    L1PostMul,
    L1PostMulImmune,
    L1PostDiv,
    L1PostPerc,
    L1PostPercImmune,
    L1PostAssign,
    L2Add,
    L2Mul,
}
impl CalcOp {
    pub(in crate::svc::calc) fn is_additive(self) -> bool {
        matches!(self, Self::L1Add | Self::L1Sub | Self::L2Add)
    }
    pub(in crate::svc::calc) fn is_multiplicative(self) -> bool {
        matches!(
            self,
            Self::L1PreMul
                | Self::L1PreDiv
                | Self::L1PostMul
                | Self::L1PostMulImmune
                | Self::L1PostDiv
                | Self::L1PostPerc
                | Self::L1PostPercImmune
                | Self::L2Mul
        )
    }
    /// Returns strength which leaves the modified value as it is, if there is any.
    pub(in crate::svc::calc) fn get_neutral_value(self) -> Option<Value> {
        match self {
            Self::L1PreMul
            | Self::L1PreDiv
            | Self::L1PostMul
            | Self::L1PostMulImmune
            | Self::L1PostDiv
            | Self::L2Mul => Some(Value::ONE),
            Self::L1Add | Self::L1Sub | Self::L1PostPerc | Self::L1PostPercImmune | Self::L2Add => Some(Value::ZERO),
            Self::L1PreAssign | Self::L1PostAssign => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl CalcOp {
    pub(in crate::svc::calc) fn from_a_op(a_op: ad::AOp) -> Self {
        match a_op {
            ad::AOp::PreAssign => Self::L1PreAssign,
            ad::AOp::PreMul => Self::L1PreMul,
            ad::AOp::PreDiv => Self::L1PreDiv,
            ad::AOp::Add => Self::L1Add,
            ad::AOp::Sub => Self::L1Sub,
            ad::AOp::PostMul => Self::L1PostMul,
            ad::AOp::PostMulImmune => Self::L1PostMulImmune,
            ad::AOp::PostDiv => Self::L1PostDiv,
            ad::AOp::PostPerc => Self::L1PostPerc,
            ad::AOp::PostPercImmune => Self::L1PostPercImmune,
            ad::AOp::PostAssign => Self::L1PostAssign,
        }
    }
}
