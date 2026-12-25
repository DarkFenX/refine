use itertools::Itertools;

use crate::{
    ItemGrpId, ItemId,
    ad::AItemGrpId,
    rd::RItemBase,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde_tuple::Serialize_tuple)
)]
#[derive(Clone)]
pub struct ValDroneGroupIssue {
    /// Drone item groups allowed by the ship.
    pub allowed_group_ids: Vec<ItemGrpId>,
    /// Drones breaking the validation and their groups.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub drone_groups: Vec<ValDroneGroupInfo>,
}

/// Drones which break the validation and their group.
#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValDroneGroupInfo {
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub drone_id: ItemId,
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub group_id: ItemGrpId,
}

impl ValIssueItemIterator for ValDroneGroupIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.drone_groups.iter().map(|drone| drone.drone_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_drone_group_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.drone_groups.is_empty(),
            false => self.drone_groups.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_drone_group_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValDroneGroupIssue> {
        if self.drone_groups.is_empty() {
            return ValResult::Passed;
        }
        let drone_groups = self
            .drone_groups
            .iter()
            .filter_map(
                |(&drone_uid, &drone_group_aid)| match opts.kfs_items.contains(&drone_uid) {
                    true => None,
                    false => Some(ValDroneGroupInfo {
                        drone_id: ctx.u_data.items.get_id_by_uid(drone_uid),
                        group_id: ItemGrpId::from_aid(drone_group_aid),
                    }),
                },
            )
            .collect_vec();
        match drone_groups.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValDroneGroupIssue {
                allowed_group_ids: self
                    .drone_group_limit
                    .iter()
                    .map(|&grp_aid| ItemGrpId::from_aid(grp_aid))
                    .collect(),
                drone_groups,
            }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
// Drone group mismatch happens when ship limits drone groups, and drone is not in them
pub(in crate::svc::vast) fn is_drone_group_mismatch(drone_group_limit: &[AItemGrpId], drone_rib: &RItemBase) -> bool {
    !drone_group_limit.is_empty() && !drone_group_limit.contains(&drone_rib.grp_id)
}
