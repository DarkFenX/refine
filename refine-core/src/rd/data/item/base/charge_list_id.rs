use crate::{num::U32NonMax, util::DenseId};

/// Item types with equal lists of charges they can load share the ID.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) struct RChargeListId(U32NonMax);
impl DenseId for RChargeListId {
    fn new(index: usize) -> Self {
        Self(U32NonMax::from_usize(index))
    }
    fn index(self) -> usize {
        self.0.into_usize()
    }
}
