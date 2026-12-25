use itertools::Itertools;

use super::shared::{get_max_resource, is_use_within_max};
use crate::{
    ItemId, Value,
    rd::{RAttrId, RState},
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UFit, UItemId},
    util::RSet,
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
pub struct ValResourceIssue {
    /// How much resource is used by all of its consumers.
    pub used: Value,
    /// Max available resource (e.g. amount of CPU produced by ship).
    pub max: Option<Value>,
    /// Consumer items and amount consumed.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub users: Vec<ValResourceItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValResourceItemInfo {
    /// Item which consumes the resource.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// How much resource is used by the item.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub used: Value,
}

impl ValIssueItemIterator for ValResourceIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.users.iter().map(|user| user.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_cpu_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
        )
    }
    pub(in crate::svc::vast::val) fn validate_calibration_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.rigs_calibration.iter().map(|(&k, &v)| (k, v)),
            ctx.ac().upgrade_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_drone_bay_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.drones_volume.iter().map(|(&k, v)| (k, v.into_value())),
            ctx.ac().drone_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_drone_bandwidth_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.drones_online_bandwidth.iter().map(|(&k, &v)| (k, v)),
            ctx.ac().drone_bandwidth,
        )
    }
    pub(in crate::svc::vast::val) fn validate_fighter_bay_all_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.fighters_volume.iter().map(|(&k, v)| (k, v.into_value())),
            ctx.ac().ftr_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_fighter_bay_inbay_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            iter_fighters_inbay_volume(ctx, self),
            ctx.ac().ftr_capacity,
        )
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_cpu_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
        )
    }
    pub(in crate::svc::vast::val) fn validate_calibration_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.rigs_calibration.iter().map(|(&k, &v)| (k, v)),
            ctx.ac().upgrade_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_drone_bay_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.drones_volume.iter().map(|(&k, v)| (k, v.into_value())),
            ctx.ac().drone_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_drone_bandwidth_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.drones_online_bandwidth.iter().map(|(&k, &v)| (k, v)),
            ctx.ac().drone_bandwidth,
        )
    }
    pub(in crate::svc::vast::val) fn validate_fighter_bay_all_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.fighters_volume.iter().map(|(&k, v)| (k, v.into_value())),
            ctx.ac().ftr_capacity,
        )
    }
    pub(in crate::svc::vast::val) fn validate_fighter_bay_inbay_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            iter_fighters_inbay_volume(ctx, self).collect_vec().into_iter(),
            ctx.ac().ftr_capacity,
        )
    }
}

fn validate_fast(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl Iterator<Item = (UItemId, Value)>,
    max_attr_rid: Option<RAttrId>,
) -> bool {
    let mut total_use = Value::ZERO;
    let mut force_pass = true;
    for (item_uid, item_use) in items {
        if force_pass && item_use > Value::FLOAT_TOLERANCE && !kfs.contains(&item_uid) {
            force_pass = false;
        }
        total_use += item_use;
    }
    if force_pass {
        return true;
    }
    let max = get_max_resource(ctx, calc, fit.ship, max_attr_rid).unwrap_or(Value::ZERO);
    is_use_within_max(total_use, max)
}
fn validate_fast_rounded(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl Iterator<Item = UItemId>,
    use_attr_rid: Option<RAttrId>,
    max_attr_rid: Option<RAttrId>,
) -> bool {
    let mut total_use = Value::ZERO;
    let mut force_pass = true;
    for item_uid in items {
        let item_use = calc.get_item_oattr_ffb_extra(ctx, item_uid, use_attr_rid, Value::ZERO);
        if force_pass && item_use > Value::FLOAT_TOLERANCE && !kfs.contains(&item_uid) {
            force_pass = false;
        }
        total_use += item_use;
    }
    if force_pass {
        return true;
    }
    let max = get_max_resource(ctx, calc, fit.ship, max_attr_rid).unwrap_or(Value::ZERO);
    total_use.rounded_to_digits(2) <= max
}

fn validate_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl ExactSizeIterator<Item = (UItemId, Value)>,
    max_attr_rid: Option<RAttrId>,
) -> ValResult<ValResourceIssue> {
    let mut total_use = Value::ZERO;
    let mut users = Vec::with_capacity(items.len());
    for (item_uid, item_use) in items {
        total_use += item_use;
        if item_use > Value::FLOAT_TOLERANCE && !kfs.contains(&item_uid) {
            let user = ValResourceItemInfo {
                item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                used: item_use,
            };
            users.push(user);
        }
    }
    if users.is_empty() {
        return ValResult::Passed;
    }
    let max = get_max_resource(ctx, calc, fit.ship, max_attr_rid);
    if is_use_within_max(total_use, max.unwrap_or(Value::ZERO)) {
        return ValResult::Passed;
    }
    ValResult::Failed(ValResourceIssue {
        used: total_use,
        max,
        users,
    })
}
fn validate_verbose_rounded(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl ExactSizeIterator<Item = UItemId>,
    use_attr_rid: Option<RAttrId>,
    max_attr_rid: Option<RAttrId>,
) -> ValResult<ValResourceIssue> {
    let mut total_use = Value::ZERO;
    let mut users = Vec::with_capacity(items.len());
    for item_uid in items {
        let item_use = calc.get_item_oattr_ffb_extra(ctx, item_uid, use_attr_rid, Value::ZERO);
        total_use += item_use;
        if item_use > Value::FLOAT_TOLERANCE && !kfs.contains(&item_uid) {
            let user = ValResourceItemInfo {
                item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                used: item_use,
            };
            users.push(user);
        }
    }
    if users.is_empty() {
        return ValResult::Passed;
    }
    total_use.round_to_digits(2);
    let max = get_max_resource(ctx, calc, fit.ship, max_attr_rid);
    if total_use <= max.unwrap_or(Value::ZERO) {
        return ValResult::Passed;
    }
    ValResult::Failed(ValResourceIssue {
        used: total_use,
        max,
        users,
    })
}

fn iter_fighters_inbay_volume(ctx: &SvcCtx, fit_data: &VastFitData) -> impl Iterator<Item = (UItemId, Value)> {
    fit_data.fighters_volume.iter().filter_map(|(&fighter_uid, volume)| {
        // Reading item state is cheaper than checking presence in fighters_online
        match ctx.u_data.items.get(fighter_uid).get_state() < RState::Online {
            true => Some((fighter_uid, volume.into_value())),
            false => None,
        }
    })
}
