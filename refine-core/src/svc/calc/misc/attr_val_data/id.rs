use crate::util::DenseId;

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) struct AttrDataId(u32);
impl DenseId for AttrDataId {
    fn new(index: usize) -> Self {
        // Count of loaded items never comes close to u32::MAX, where the constant is
        Self(index as u32)
    }
    fn index(self) -> usize {
        self.0 as usize
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Constants
////////////////////////////////////////////////////////////////////////////////////////////////////
impl AttrDataId {
    // Never points to data (since items are non-max 32-bit IDs), so there is no need to check for
    // it separately
    pub(super) const NONE: Self = Self(u32::MAX);
}
