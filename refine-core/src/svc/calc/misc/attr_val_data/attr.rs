use crate::svc::calc::{CalcAttrVals, ItemAttrPostproc};

#[derive(Copy, Clone, Default)]
pub(in crate::svc::calc) struct AttrEntry {
    pub(in crate::svc::calc) value: Option<CalcAttrVals>,
    pub(in crate::svc::calc) postproc: Option<ItemAttrPostproc>,
}
