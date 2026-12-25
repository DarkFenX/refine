use itertools::Itertools;

use crate::{
    ItemId, SlotIndex,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
    util::{RMapRSet, RSet},
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde::Serialize),
    serde(transparent)
)]
#[derive(Clone)]
pub struct ValSlotIndexIssue {
    /// Slot number and items trying to take it.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub slot_users: Vec<ValSlotIndexSlotInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Clone)]
pub struct ValSlotIndexSlotInfo {
    /// Slot number.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub slot: SlotIndex,
    /// Multiple items attempting to use one slot.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub item_ids: Vec<ItemId>,
}

impl ValIssueItemIterator for ValSlotIndexIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.slot_users
            .iter()
            .flat_map(|slot| slot.item_ids.iter().copied())
            .collect_vec()
            .into_iter()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_implant_slot_index_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        validate_slot_index_fast(&opts.kfs_items, &self.slotted_implants)
    }
    pub(in crate::svc::vast::val) fn validate_booster_slot_index_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        validate_slot_index_fast(&opts.kfs_items, &self.slotted_boosters)
    }
    pub(in crate::svc::vast::val) fn validate_subsystem_slot_index_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        validate_slot_index_fast(&opts.kfs_items, &self.slotted_subsystems)
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_implant_slot_index_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValSlotIndexIssue> {
        validate_slot_index_verbose(&opts.kfs_items, ctx, &self.slotted_implants)
    }
    pub(in crate::svc::vast::val) fn validate_booster_slot_index_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValSlotIndexIssue> {
        validate_slot_index_verbose(&opts.kfs_items, ctx, &self.slotted_boosters)
    }
    pub(in crate::svc::vast::val) fn validate_subsystem_slot_index_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValSlotIndexIssue> {
        validate_slot_index_verbose(&opts.kfs_items, ctx, &self.slotted_subsystems)
    }
}

fn validate_slot_index_fast(kfs: &RSet<UItemId>, data: &RMapRSet<SlotIndex, UItemId>) -> bool {
    data.values()
        .all(|mut item_uids| item_uids.len() < 2 || item_uids.all(|item_uid| kfs.contains(item_uid)))
}
fn validate_slot_index_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    data: &RMapRSet<SlotIndex, UItemId>,
) -> ValResult<ValSlotIndexIssue> {
    let mut slot_users = Vec::new();
    for (&slot_index, users) in data.iter() {
        if users.len() >= 2 {
            let users = users
                .filter_map(|&item_uid| match kfs.contains(&item_uid) {
                    true => None,
                    false => Some(ctx.u_data.items.get_id_by_uid(item_uid)),
                })
                .collect_vec();
            if !users.is_empty() {
                slot_users.push(ValSlotIndexSlotInfo {
                    slot: slot_index,
                    item_ids: users,
                });
            }
        }
    }
    match slot_users.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValSlotIndexIssue { slot_users }),
    }
}

// Slot is taken when some item uses it already; any other item put into it fails validation
pub(in crate::svc::vast) fn is_slot_index_taken(data: &RMapRSet<SlotIndex, UItemId>, slot: SlotIndex) -> bool {
    data.get(&slot).len() > 0
}
