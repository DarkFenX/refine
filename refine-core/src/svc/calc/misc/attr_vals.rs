use crate::{Value, num::ValueNiched};

#[derive(Copy, Clone)]
pub(crate) struct CalcAttrVals {
    // Rarely used, makes space for all the types wrapping this one to get wrapped into None
    pub(crate) base: ValueNiched,
    // In general, L1 represents dogma value (and is the value dogma uses for modifying other
    // attributes), and L2 includes other modifications built on top of it. But, depending on
    // context, it can differ. For example, for rounded attributes, L1 is rounded against a fit,
    // L2 - in favor of it.
    pub(crate) modified_l1: Value,
    pub(crate) modified_l2: Value,
}
impl CalcAttrVals {
    pub(in crate::svc::calc) fn get_value(&self, kind: CalcValueKind) -> Value {
        match kind {
            CalcValueKind::Level1 => self.modified_l1,
            CalcValueKind::Level2 => self.modified_l2,
        }
    }
}

#[derive(std::marker::ConstParamTy, Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::calc) enum CalcValueKind {
    Level1,
    Level2,
}
