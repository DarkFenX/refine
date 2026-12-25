use itertools::Itertools;

use crate::{
    ItemId, SecZone, SecZoneCorruption, Value,
    svc::{
        Calc, SvcCtx,
        funcs::{is_attr_flag_set, is_oattr_flag_set},
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
    util::{RMap, RSet},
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
pub struct ValItemSecZoneIssue {
    /// Solar system security zone.
    pub zone: SecZone,
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValItemSecZoneItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Clone)]
pub struct ValItemSecZoneItemInfo {
    /// Item which cannot be used in current security zone.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// Security zones the item can be used in.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub allowed_zones: Vec<SecZone>,
}

impl ValIssueItemIterator for ValItemSecZoneIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.items.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_sec_zone_fitted_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        flags_check_fast(
            &opts.kfs_items,
            ctx,
            calc,
            &self.sec_zone_fitted,
            Some(&self.sec_zone_fitted_wspace_banned),
        )
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_online_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> bool {
        class_check_fast(&opts.kfs_items, ctx, &self.sec_zone_online_class)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_active_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        flags_check_fast(&opts.kfs_items, ctx, calc, &self.sec_zone_active, None)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_unonlineable_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> bool {
        class_check_fast(&opts.kfs_items, ctx, &self.sec_zone_unonlineable_class)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_unactivable_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        flags_check_fast(&opts.kfs_items, ctx, calc, &self.sec_zone_unactivable, None)
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_sec_zone_fitted_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValItemSecZoneIssue> {
        flags_check_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            &self.sec_zone_fitted,
            Some(&self.sec_zone_fitted_wspace_banned),
        )
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_online_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValItemSecZoneIssue> {
        class_check_verbose(&opts.kfs_items, ctx, &self.sec_zone_online_class)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_active_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValItemSecZoneIssue> {
        flags_check_verbose(&opts.kfs_items, ctx, calc, &self.sec_zone_active, None)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_unonlineable_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValItemSecZoneIssue> {
        class_check_verbose(&opts.kfs_items, ctx, &self.sec_zone_unonlineable_class)
    }
    pub(in crate::svc::vast::val) fn validate_sec_zone_unactivable_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValItemSecZoneIssue> {
        flags_check_verbose(&opts.kfs_items, ctx, calc, &self.sec_zone_unactivable, None)
    }
}

// Disallowed/allowed flag validators
fn flags_check_fast(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    items_main: &RSet<UItemId>,
    items_wspace_banned: Option<&RSet<UItemId>>,
) -> bool {
    match ctx.u_data.sec_zone {
        SecZone::HiSec(corruption) => {
            for &item_uid in items_main.iter() {
                if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_empire_space).unwrap_or(false)
                    || is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_hisec).unwrap_or(false)
                {
                    match corruption {
                        // No corruption in actual security zone - fail
                        SecZoneCorruption::None => {
                            if !kfs.contains(&item_uid) {
                                return false;
                            }
                        }
                        // If corrupted, check if module is allowed in corrupted hisec
                        SecZoneCorruption::C5 => {
                            if !is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_hisec)
                                .unwrap_or(false)
                                && !kfs.contains(&item_uid)
                            {
                                return false;
                            }
                        }
                    }
                }
            }
            true
        }
        SecZone::LowSec(corruption) => {
            if let Some(disallow_in_empire_space_rid) = ctx.ac().disallow_in_empire_space {
                for &item_uid in items_main.iter() {
                    if is_attr_flag_set(ctx, calc, item_uid, disallow_in_empire_space_rid).unwrap_or(false) {
                        match corruption {
                            // No corruption in actual security zone - fail
                            SecZoneCorruption::None => {
                                if !kfs.contains(&item_uid) {
                                    return false;
                                }
                            }
                            // If corrupted, check if module is allowed in corrupted lowsec
                            SecZoneCorruption::C5 => {
                                if !is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_lowsec)
                                    .unwrap_or(false)
                                    && !kfs.contains(&item_uid)
                                {
                                    return false;
                                }
                            }
                        }
                    }
                }
            }
            true
        }
        SecZone::Hazard => {
            if let Some(disallow_in_hazard_rid) = ctx.ac().disallow_in_hazard {
                for &item_uid in items_main.iter() {
                    if is_attr_flag_set(ctx, calc, item_uid, disallow_in_hazard_rid).unwrap_or(false)
                        && !kfs.contains(&item_uid)
                    {
                        return false;
                    }
                }
            }
            true
        }
        // No limits for nullsec
        SecZone::NullSec => true,
        // Supercap ban for w-space
        SecZone::WSpace => match items_wspace_banned {
            Some(items_wspace_banned) => items_wspace_banned.is_subset(kfs),
            None => true,
        },
    }
}
fn flags_check_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    items_main: &RSet<UItemId>,
    items_wspace_banned: Option<&RSet<UItemId>>,
) -> ValResult<ValItemSecZoneIssue> {
    let mut failed_item_uids = Vec::new();
    match ctx.u_data.sec_zone {
        SecZone::HiSec(corruption) => {
            for &item_uid in items_main.iter() {
                if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_empire_space).unwrap_or(false)
                    || is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_hisec).unwrap_or(false)
                {
                    match corruption {
                        // No corruption in actual security zone - fail
                        SecZoneCorruption::None => {
                            if !kfs.contains(&item_uid) {
                                failed_item_uids.push(item_uid);
                            }
                        }
                        // If corrupted, check if module is allowed in corrupted hisec
                        SecZoneCorruption::C5 => {
                            if !is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_hisec)
                                .unwrap_or(false)
                                && !kfs.contains(&item_uid)
                            {
                                failed_item_uids.push(item_uid);
                            }
                        }
                    }
                }
            }
        }
        SecZone::LowSec(corruption) => {
            for &item_uid in items_main.iter() {
                if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_empire_space).unwrap_or(false) {
                    match corruption {
                        // No corruption in actual security zone - fail
                        SecZoneCorruption::None => {
                            if !kfs.contains(&item_uid) {
                                failed_item_uids.push(item_uid);
                            }
                        }
                        // If corrupted, check if module is allowed in corrupted lowsec
                        SecZoneCorruption::C5 => {
                            if !is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_lowsec)
                                .unwrap_or(false)
                                && !kfs.contains(&item_uid)
                            {
                                failed_item_uids.push(item_uid);
                            }
                        }
                    }
                }
            }
        }
        SecZone::Hazard => {
            for &item_uid in items_main.iter() {
                if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_hazard).unwrap_or(false)
                    && !kfs.contains(&item_uid)
                {
                    failed_item_uids.push(item_uid);
                }
            }
        }
        // No limits for nullsec
        SecZone::NullSec => (),
        // Supercap ban for w-space
        SecZone::WSpace => {
            if let Some(items_wspace_banned) = items_wspace_banned {
                failed_item_uids.extend(items_wspace_banned.difference(kfs).copied());
            }
        }
    };
    match failed_item_uids.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValItemSecZoneIssue {
            zone: ctx.u_data.sec_zone,
            items: failed_item_uids
                .iter()
                .map(|&item_uid| ValItemSecZoneItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    allowed_zones: get_allowed_sec_zones(ctx, calc, item_uid, items_wspace_banned),
                })
                .collect(),
        }),
    }
}
fn get_allowed_sec_zones(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    items_wspace_banned: Option<&RSet<UItemId>>,
) -> Vec<SecZone> {
    let mut allowed_zones = Vec::new();
    let disallow_empire = is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_empire_space).unwrap_or(false);
    // Hisec
    match disallow_empire || is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_hisec).unwrap_or(false) {
        true => {
            if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_hisec).unwrap_or(false) {
                allowed_zones.push(SecZone::HiSec(SecZoneCorruption::C5))
            }
        }
        false => allowed_zones.push(SecZone::HiSec(SecZoneCorruption::None)),
    }
    // Lowsec
    match disallow_empire {
        true => {
            if is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().allow_in_fully_corrupted_lowsec).unwrap_or(false) {
                allowed_zones.push(SecZone::LowSec(SecZoneCorruption::C5))
            }
        }
        false => allowed_zones.push(SecZone::LowSec(SecZoneCorruption::None)),
    }
    // Nullsec
    allowed_zones.push(SecZone::NullSec);
    // W-space
    if match items_wspace_banned {
        Some(items_wspace_banned) => !items_wspace_banned.contains(&item_uid),
        None => true,
    } {
        allowed_zones.push(SecZone::WSpace);
    }
    // Zarzakh
    if !is_oattr_flag_set(ctx, calc, item_uid, ctx.ac().disallow_in_hazard).unwrap_or(false) {
        allowed_zones.push(SecZone::Hazard);
    }
    allowed_zones
}

// Security class validators
fn class_check_fast(kfs: &RSet<UItemId>, ctx: &SvcCtx, limitable_items: &RMap<UItemId, Value>) -> bool {
    if limitable_items.is_empty() {
        return true;
    }
    let current_sec_class = zone_to_class(ctx.u_data.sec_zone);
    for (&item_uid, &item_sec_class) in limitable_items.iter() {
        if current_sec_class > item_sec_class && !kfs.contains(&item_uid) {
            return false;
        }
    }
    true
}
fn class_check_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    limitable_items: &RMap<UItemId, Value>,
) -> ValResult<ValItemSecZoneIssue> {
    if limitable_items.is_empty() {
        return ValResult::Passed;
    }
    let current_class = zone_to_class(ctx.u_data.sec_zone);
    let items = limitable_items
        .iter()
        .filter_map(
            |(&item_uid, &item_sec_class)| match item_sec_class < current_class && !kfs.contains(&item_uid) {
                true => Some(ValItemSecZoneItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    allowed_zones: class_to_allowed_zones(item_sec_class),
                }),
                false => None,
            },
        )
        .collect_vec();
    match items.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValItemSecZoneIssue {
            zone: ctx.u_data.sec_zone,
            items,
        }),
    }
}
fn zone_to_class(zone: SecZone) -> Value {
    match zone {
        SecZone::HiSec(..) => Value::TWO,
        SecZone::LowSec(..) => Value::ONE,
        _ => Value::ZERO,
    }
}
fn class_to_allowed_zones(class: Value) -> Vec<SecZone> {
    if class >= Value::TWO {
        return vec![
            SecZone::HiSec(SecZoneCorruption::None),
            SecZone::LowSec(SecZoneCorruption::None),
            SecZone::NullSec,
            SecZone::WSpace,
            SecZone::Hazard,
        ];
    }
    if class >= Value::ONE {
        return vec![
            SecZone::LowSec(SecZoneCorruption::None),
            SecZone::NullSec,
            SecZone::WSpace,
            SecZone::Hazard,
        ];
    }
    if class >= Value::ZERO {
        return vec![SecZone::NullSec, SecZone::WSpace, SecZone::Hazard];
    }
    Vec::new()
}
