use smallvec::SmallVec;

use super::key::TwinKey;
use crate::ud::UItemId;

/// A single "twin", a pack of items with equal attributes.
#[derive(Clone)]
pub(in crate::svc::calc::misc::attr_val_data) struct TwinSet {
    pub(super) key: TwinKey,
    // 8 to be sufficient for a full rack of guns
    pub(super) item_uids: SmallVec<[UItemId; 8]>,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(super) struct TwinSetPosition(u32);
impl TwinSetPosition {
    /// An item is not listed with any twins (which does not necessarily mean there are no twins for
    /// it).
    pub(super) const NONE: Self = Self(u32::MAX);
    pub(super) fn from_usize(position: usize) -> Self {
        // Count of twins never comes close to u32::MAX, where the constant is
        Self(position as u32)
    }
    pub(super) fn into_usize(self) -> usize {
        self.0 as usize
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        ud::{UData, UItem},
    };

    impl TwinSet {
        pub(in crate::svc::calc::misc::attr_val_data::twins) fn consistency_check(
            &self,
            u_data: &UData,
        ) -> DebugResult {
            // Twins have to run the same effects, and hold or be held by items which do as well
            for item_uids in self.item_uids.windows(2) {
                let [item1, item2] = [item_uids[0], item_uids[1]].map(|v| u_data.items.get(v));
                if !are_same_for_twins(item1, item2) {
                    return Err(Default::default());
                }
                match (item1.get_other_uid(), item2.get_other_uid()) {
                    (Some(other1_uid), Some(other2_uid))
                        if are_same_for_twins(u_data.items.get(other1_uid), u_data.items.get(other2_uid)) => {}
                    (None, None) => (),
                    _ => return Err(Default::default()),
                }
            }
            Ok(())
        }
    }

    fn are_same_for_twins(item1: &UItem, item2: &UItem) -> bool {
        let [count1, count2] = [item1, item2].map(|item| match item {
            UItem::Fighter(fighter) => fighter.get_count_effective(),
            _ => None,
        });
        count1 == count2
            && item1.get_fit_uid() == item2.get_fit_uid()
            && item1.get_rendered_type_aid() == item2.get_rendered_type_aid()
            && item1.get_mutation_data().is_none()
            && item2.get_mutation_data().is_none()
            && match (item1.get_reffs(), item2.get_reffs()) {
                (Some(reffs1), Some(reffs2)) => {
                    reffs1.iter().len() == reffs2.iter().len() && reffs1.iter().all(|v| reffs2.contains(v))
                }
                (None, None) => true,
                _ => false,
            }
    }
}
