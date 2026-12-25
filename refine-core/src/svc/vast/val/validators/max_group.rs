use itertools::Itertools;

use crate::{
    Count, ItemGrpId, ItemId,
    ad::AItemGrpId,
    rd::RAttrId,
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
    util::{RMapRMap, RSet},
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
pub struct ValMaxGroupIssue {
    /// Map between group IDs which had failed items, and detailed group info.
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub groups: Vec<ValMaxGroupGroupInfo>,
}

#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde_tuple::Serialize_tuple)
)]
#[derive(Clone)]
pub struct ValMaxGroupGroupInfo {
    /// Group which has failed items.
    pub group_id: ItemGrpId,
    /// Items of the group, which are in high enough state to count for validation purposes.
    pub group_item_ids: Vec<ItemId>,
    /// Offending items and their group limits.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValMaxGroupItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValMaxGroupItemInfo {
    /// Item which failed validation.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// Max count of items in the group for this item not to fail the validation.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub limit: Count,
}

impl ValIssueItemIterator for ValMaxGroupIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.groups
            .iter()
            .flat_map(|group| group.items.iter().map(|item| item.item_id))
            .collect_vec()
            .into_iter()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_max_group_fitted_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_svcs_rigs_max_group_fitted,
            ctx.ac().max_group_fitted,
        )
    }
    pub(in crate::svc::vast::val) fn validate_max_group_online_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_svcs_max_group_online,
            ctx.ac().max_group_online,
        )
    }
    pub(in crate::svc::vast::val) fn validate_max_group_active_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_max_group_active,
            ctx.ac().max_group_active,
        )
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_max_group_fitted_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValMaxGroupIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_svcs_rigs_max_group_fitted,
            ctx.ac().max_group_fitted,
        )
    }
    pub(in crate::svc::vast::val) fn validate_max_group_online_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValMaxGroupIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_svcs_max_group_online,
            ctx.ac().max_group_online,
        )
    }
    pub(in crate::svc::vast::val) fn validate_max_group_active_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValMaxGroupIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            &self.mods_max_group_active,
            ctx.ac().max_group_active,
        )
    }
}

fn validate_fast(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    max_group: &RMapRMap<AItemGrpId, UItemId, bool>,
    attr_rid: Option<RAttrId>,
) -> bool {
    let Some(attr_rid) = attr_rid else {
        return true;
    };
    for group_items in max_group.values() {
        let actual = Count::from_usize_clamped(group_items.len());
        for (&item_uid, &limited) in group_items.iter() {
            if !limited {
                continue;
            }
            if let Some(allowed) = get_max_allowed_item_count(ctx, calc, item_uid, attr_rid)
                && actual > allowed
                && !kfs.contains(&item_uid)
            {
                return false;
            }
        }
    }
    true
}

fn validate_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    max_group: &RMapRMap<AItemGrpId, UItemId, bool>,
    attr_rid: Option<RAttrId>,
) -> ValResult<ValMaxGroupIssue> {
    let Some(attr_rid) = attr_rid else {
        return ValResult::Passed;
    };
    let mut groups = Vec::new();
    for (&item_grp_aid, group_items) in max_group.iter() {
        let actual = Count::from_usize_clamped(group_items.len());
        let mut items = Vec::new();
        for (&item_uid, &limited) in group_items.iter() {
            if !limited {
                continue;
            }
            if let Some(item_limit) = get_max_allowed_item_count(ctx, calc, item_uid, attr_rid)
                && actual > item_limit
                && !kfs.contains(&item_uid)
            {
                items.push(ValMaxGroupItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    limit: item_limit,
                });
            }
        }
        if !items.is_empty() {
            groups.push(ValMaxGroupGroupInfo {
                group_id: ItemGrpId::from_aid(item_grp_aid),
                group_item_ids: group_items
                    .keys()
                    .map(|&group_item_uid| ctx.u_data.items.get_id_by_uid(group_item_uid))
                    .collect(),
                items,
            });
        }
    }
    match groups.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValMaxGroupIssue { groups }),
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_max_allowed_item_count(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, attr_rid: RAttrId) -> Option<Count> {
    let limit = Count::from_value_rounded(calc.get_item_attr_oextra(ctx, item_uid, attr_rid).unwrap());
    // Limit of 0 means no limit
    match limit > Count::ZERO {
        true => Some(limit),
        false => None,
    }
}
