use crate::{
    ItemId, PValue, Value,
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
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
pub struct ValUnusableCapIssue {
    /// Cap use of any item can't exceed this value.
    pub max_cap: PValue,
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValUnusableCapItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValUnusableCapItemInfo {
    /// Item which fails the validation.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// Cap amount this item takes per cycle.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub cap_use: PValue,
}

impl ValIssueItemIterator for ValUnusableCapIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.items.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_unusable_cap_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        ship_uid: Option<UItemId>,
    ) -> bool {
        let Some(ship_uid) = ship_uid else {
            return true;
        };
        if self.mods_cap_consumers.is_empty() {
            return true;
        }
        // Pass validation if ship is not loaded
        let max_cap = match calc.get_item_oattr_afb_l2o(ctx, ship_uid, ctx.ac().capacitor_capacity, Value::ZERO) {
            Some(max_cap) => PValue::from_finite_value_clamped(max_cap),
            None => return true,
        };
        for &item_uid in self.mods_cap_consumers.iter() {
            if get_max_cap_use(ctx, calc, item_uid) > max_cap && !opts.kfs_items.contains(&item_uid) {
                return false;
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_unusable_cap_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        ship_uid: Option<UItemId>,
    ) -> ValResult<ValUnusableCapIssue> {
        let Some(ship_uid) = ship_uid else {
            return ValResult::Passed;
        };
        if self.mods_cap_consumers.is_empty() {
            return ValResult::Passed;
        }
        // Pass validation if ship is not loaded
        let max_cap = match calc.get_item_oattr_afb_l2o(ctx, ship_uid, ctx.ac().capacitor_capacity, Value::ZERO) {
            Some(max_cap) => PValue::from_finite_value_clamped(max_cap),
            None => return ValResult::Passed,
        };
        let mut items = Vec::new();
        for &item_uid in self.mods_cap_consumers.iter() {
            let cap_use = get_max_cap_use(ctx, calc, item_uid);
            if cap_use > max_cap && !opts.kfs_items.contains(&item_uid) {
                items.push(ValUnusableCapItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    cap_use,
                });
            }
        }
        match items.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValUnusableCapIssue { max_cap, items }),
        }
    }
}

fn get_max_cap_use(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> PValue {
    let attr_rids = ctx.u_data.items.get(item_uid).get_cap_use_attr_rids().unwrap();
    attr_rids
        .iter()
        .map(|&attr_rid| calc.get_item_oattr_ffb_l2(ctx, item_uid, Some(attr_rid), Value::ZERO))
        .max()
        .map_or(PValue::ZERO, PValue::from_finite_value_clamped)
}
