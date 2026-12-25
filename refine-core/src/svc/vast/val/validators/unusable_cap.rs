use crate::{
    ItemId, PValue, UnitInterval, Value,
    nd::{NEffectGeneralOutputGetter, NEffectOutputGetter},
    rd::RItemCapConsumer,
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UItem, UItemId},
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
        let max_cap = match calc.get_item_oattr_afb_oextra(ctx, ship_uid, ctx.ac().capacitor_capacity, Value::ZERO) {
            Some(max_cap) => PValue::from_finite_value_clamped(max_cap),
            None => return true,
        };
        for &item_uid in self.mods_cap_consumers.iter() {
            let u_item = ctx.u_data.items.get(item_uid);
            for cap_consumer in u_item.get_cap_consumers().unwrap().iter() {
                let Some(cap_consumed) = get_cap_consumption_instance(ctx, calc, item_uid, u_item, cap_consumer) else {
                    continue;
                };
                if cap_consumed > max_cap && !opts.kfs_items.contains(&item_uid) {
                    return false;
                }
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
        let max_cap = match calc.get_item_oattr_afb_oextra(ctx, ship_uid, ctx.ac().capacitor_capacity, Value::ZERO) {
            Some(max_cap) => PValue::from_finite_value_clamped(max_cap),
            None => return ValResult::Passed,
        };
        let mut items = Vec::new();
        for &item_uid in self.mods_cap_consumers.iter() {
            let u_item = ctx.u_data.items.get(item_uid);
            let Some(max_item_use) = u_item
                .get_cap_consumers()
                .unwrap()
                .iter()
                .filter_map(|cap_consumer| get_cap_consumption_instance(ctx, calc, item_uid, u_item, cap_consumer))
                .max()
            else {
                continue;
            };
            if max_item_use > max_cap && !opts.kfs_items.contains(&item_uid) {
                items.push(ValUnusableCapItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    cap_use: max_item_use,
                });
            }
        }
        match items.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValUnusableCapIssue { max_cap, items }),
        }
    }
}

#[inline(always)]
fn get_cap_consumption_instance(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    u_item: &UItem,
    cap_consumer: &RItemCapConsumer,
) -> Option<PValue> {
    let r_effect = ctx.u_data.get_rd().get_effect_by_rid(cap_consumer.effect_rid);
    let mut cap_consumed =
        match cap_consumer.opc_spec.base {
            // Same value the getter returns as output instance, without building whole output
            NEffectGeneralOutputGetter::CapConsumer => PValue::from_finite_value_clamped(
                calc.get_item_oattr_ffb_dogma(ctx, item_uid, r_effect.discharge_attr_rid, Value::ZERO),
            ),
            base => base.get(ctx, calc, item_uid, r_effect, ())?.get_instance(),
        };
    // Just assume chargedness is 100% when there is a charge for simplicity. The only case it's
    // needed in this case (ASBs) chargedness is ignored anyway.
    if let Some(charge_mult_getter) = cap_consumer.opc_spec.charge_mult
        && u_item.get_charge_uid().is_some()
        && let Some(charge_mult) = charge_mult_getter.get(ctx, calc, item_uid, UnitInterval::ONE)
    {
        cap_consumed *= charge_mult;
    }
    Some(cap_consumed)
}
