use crate::ad::{AItemGrpId, AItemId};

/// Group and skill requirements of an item type, squashed into a few bits to serve as a bloom
/// filter.
///
/// It is a cheap way to tell that something, which affects items with specific group or skill
/// requirement, does not affect an item: there can be false positives, but not false negatives.
#[derive(Copy, Clone)]
pub(crate) struct RAffecteeMask(u64);
impl RAffecteeMask {
    /// Has something in common with every item.
    pub(crate) const ANY: Self = Self(u64::MAX);
    pub(crate) fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RAffecteeMask {
    pub(super) fn from_item(grp_id: AItemGrpId, srqs: impl Iterator<Item = AItemId>) -> Self {
        srqs.fold(Self::from_grp(grp_id), |mask, srq_type_aid| {
            Self(mask.0 | Self::from_srq(srq_type_aid).0)
        })
    }
    pub(crate) fn from_grp(grp_id: AItemGrpId) -> Self {
        Self::from_id(grp_id.into_i32())
    }
    pub(crate) fn from_srq(srq_type_aid: AItemId) -> Self {
        Self::from_id(srq_type_aid.into_i32())
    }
    fn from_id(id: i32) -> Self {
        Self(1 << (id.cast_unsigned() % u64::BITS))
    }
}
