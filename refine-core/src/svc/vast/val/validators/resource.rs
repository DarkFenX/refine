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
    val::{ValFailItemIterator, ValResult},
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
pub struct ValResourceFail {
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

impl ValFailItemIterator for ValResourceFail {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.users.iter().map(|user| user.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_cpu_optimistic_fast(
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
            get_optimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_cpu_pessimistic_fast(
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
            get_pessimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_optimistic_fast(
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
            get_optimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_pessimistic_fast(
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
            get_pessimistic_val,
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
    pub(in crate::svc::vast::val) fn validate_cpu_optimistic_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceFail> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
            get_optimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_cpu_pessimistic_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceFail> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
            get_pessimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_optimistic_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceFail> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
            get_optimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_powergrid_pessimistic_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceFail> {
        validate_verbose_rounded(
            &opts.kfs_items,
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
            get_pessimistic_val,
        )
    }
    pub(in crate::svc::vast::val) fn validate_calibration_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValResourceFail> {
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
    ) -> ValResult<ValResourceFail> {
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
    ) -> ValResult<ValResourceFail> {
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
    ) -> ValResult<ValResourceFail> {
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
    ) -> ValResult<ValResourceFail> {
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
fn validate_fast_rounded<G>(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl Iterator<Item = UItemId>,
    use_attr_rid: Option<RAttrId>,
    max_attr_rid: Option<RAttrId>,
    get_val: G,
) -> bool
where
    G: Fn(&SvcCtx, &mut Calc, UItemId, Option<RAttrId>) -> Option<Value>,
{
    let mut total_use = Value::ZERO;
    let mut force_pass = true;
    for item_uid in items {
        let item_use = get_val(ctx, calc, item_uid, use_attr_rid).unwrap_or(Value::ZERO);
        if force_pass && item_use > Value::FLOAT_TOLERANCE && !kfs.contains(&item_uid) {
            force_pass = false;
        }
        total_use += item_use;
    }
    if force_pass {
        return true;
    }
    let max = fit
        .ship
        .and_then(|ship_uid| get_val(ctx, calc, ship_uid, max_attr_rid))
        .unwrap_or(Value::ZERO);
    float_unerr_round(ctx, use_attr_rid, total_use) <= max
}

fn validate_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl ExactSizeIterator<Item = (UItemId, Value)>,
    max_attr_rid: Option<RAttrId>,
) -> ValResult<ValResourceFail> {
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
    ValResult::Failed(ValResourceFail {
        used: total_use,
        max,
        users,
    })
}
fn validate_verbose_rounded<G>(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl ExactSizeIterator<Item = UItemId>,
    use_attr_rid: Option<RAttrId>,
    max_attr_rid: Option<RAttrId>,
    get_val: G,
) -> ValResult<ValResourceFail>
where
    G: Fn(&SvcCtx, &mut Calc, UItemId, Option<RAttrId>) -> Option<Value>,
{
    let mut total_use = Value::ZERO;
    let mut users = Vec::with_capacity(items.len());
    for item_uid in items {
        let item_use = get_val(ctx, calc, item_uid, use_attr_rid).unwrap_or(Value::ZERO);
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
    let total_use = float_unerr_round(ctx, use_attr_rid, total_use);
    let max = fit.ship.and_then(|ship_uid| get_val(ctx, calc, ship_uid, max_attr_rid));
    if total_use <= max.unwrap_or(Value::ZERO) {
        return ValResult::Passed;
    }
    ValResult::Failed(ValResourceFail {
        used: total_use,
        max,
        users,
    })
}

// Getters of values which are rounded, return None if item is not loaded
fn get_optimistic_val(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, attr_rid: Option<RAttrId>) -> Option<Value> {
    calc.get_item_oattr_afb_ol2(ctx, item_uid, attr_rid, Value::ZERO)
}
fn get_pessimistic_val(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, attr_rid: Option<RAttrId>) -> Option<Value> {
    let Some(attr_rid) = attr_rid else {
        return get_optimistic_val(ctx, calc, item_uid, attr_rid);
    };
    let cval = calc.get_item_attr_rfull(ctx, item_uid, attr_rid).ok()?;
    Some(match ctx.u_data.get_rd().get_attr_by_rid(attr_rid).rounding {
        // Nothing is applied after L1 value, dev checks ensure that
        Some(rounding) => rounding.round_pessimistic(cval.modified_l1),
        None => cval.modified_l2,
    })
}

fn float_unerr_round(ctx: &SvcCtx, attr_rid: Option<RAttrId>, value: Value) -> Value {
    match attr_rid {
        Some(attr_rid) => ctx.u_data.get_rd().get_attr_by_rid(attr_rid).float_unerr_round(value),
        None => value,
    }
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
