use crate::{num::U32NonMax, svc::calc::CALC_MAX_ATTR_INDEX, util::DenseId};

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) struct RAttrId(U32NonMax);
impl RAttrId {
    pub(crate) const MAX_INDEX: usize = CALC_MAX_ATTR_INDEX;
}

impl DenseId for RAttrId {
    fn new(index: usize) -> Self {
        Self(U32NonMax::from_usize(index))
    }
    fn index(self) -> usize {
        self.0.into_usize()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl RAttrId {
        pub(crate) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            // Will crash if attr ID is not valid
            u_data.get_rd().get_attr_by_rid(*self);
            Ok(())
        }
    }
}
