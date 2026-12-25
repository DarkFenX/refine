use itertools::Itertools;

use crate::{
    Count, ItemId,
    rd::RAttrId,
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, shared::get_attr_as_count, val::ValOptionEnabledInt},
    },
    ud::{UFit, UItemId},
    util::RSet,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Clone)]
pub struct ValUnusableSlotIssue {
    /// How many slots available (when this validation fails, it's either None or 0).
    pub max: Option<Count>,
    /// IDs of items which would attempt to take those slots if you used them.
    pub users: Vec<ItemId>,
}

impl ValIssueItemIterator for ValUnusableSlotIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.users.iter().copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_unlaunchable_drone_slot_fast(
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
            fit.character,
            ctx.ac().max_active_drones,
            &fit.drones,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_fighter_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        validate_fast(&opts.kfs_items, ctx, calc, fit.ship, ctx.ac().ftr_tubes, &fit.fighters)
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_heavy_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_heavy_slots,
            &self.heavy_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_light_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_light_slots,
            &self.light_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_support_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_support_slots,
            &self.support_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_heavy_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_st_heavy_slots,
            &self.st_heavy_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_light_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_st_light_slots,
            &self.st_light_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_support_fighter_fast(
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
            fit.ship,
            ctx.ac().ftr_st_support_slots,
            &self.st_support_fighters,
        )
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_unlaunchable_drone_slot_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.character,
            ctx.ac().max_active_drones,
            &fit.drones,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(&opts.kfs_items, ctx, calc, fit.ship, ctx.ac().ftr_tubes, &fit.fighters)
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_heavy_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_heavy_slots,
            &self.heavy_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_light_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_light_slots,
            &self.light_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_support_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_support_slots,
            &self.support_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_heavy_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_st_heavy_slots,
            &self.st_heavy_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_light_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_st_light_slots,
            &self.st_light_fighters,
        )
    }
    pub(in crate::svc::vast::val) fn validate_unlaunchable_st_support_fighter_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValUnusableSlotIssue> {
        validate_verbose(
            &opts.kfs_items,
            ctx,
            calc,
            fit.ship,
            ctx.ac().ftr_st_support_slots,
            &self.st_support_fighters,
        )
    }
}

fn validate_fast(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    max_item_uid: Option<UItemId>,
    max_attr_rid: Option<RAttrId>,
    users: &RSet<UItemId>,
) -> bool {
    if users.is_empty() {
        return true;
    }
    let max = get_attr_as_count(ctx, calc, max_item_uid, max_attr_rid).unwrap_or(Count::ZERO);
    if max > Count::ZERO {
        return true;
    }
    users.is_subset(kfs)
}
fn validate_verbose(
    kfs: &RSet<UItemId>,
    ctx: &SvcCtx,
    calc: &mut Calc,
    max_item_uid: Option<UItemId>,
    max_attr_rid: Option<RAttrId>,
    users: &RSet<UItemId>,
) -> ValResult<ValUnusableSlotIssue> {
    if users.is_empty() {
        return ValResult::Passed;
    }
    let max = get_attr_as_count(ctx, calc, max_item_uid, max_attr_rid);
    if max.unwrap_or(Count::ZERO) > Count::ZERO {
        return ValResult::Passed;
    }
    let users = users
        .difference(kfs)
        .map(|&item_uid| ctx.u_data.items.get_id_by_uid(item_uid))
        .collect_vec();
    match users.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValUnusableSlotIssue { max, users }),
    }
}
