use crate::{
    EffectId, ItemId, PValue,
    stats::StatCritOptions,
    svc::{
        Calc, EffectSpec, SvcCtx, funcs,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
    util::RMap,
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
pub struct ValEffectStopperIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValEffectStopperItemInfo>,
}

/// Item and its running effects which should be stopped.
#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Clone)]
pub struct ValEffectStopperItemInfo {
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub effect_ids: Vec<EffectId>,
}

impl ValIssueItemIterator for ValEffectStopperIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.items.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_effect_stopper_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        for (&stopped_espec, stopper_especs) in self.stopped_effects.iter() {
            let stopped_u_item = ctx.u_data.items.get(stopped_espec.item_uid);
            if let Some(stopped_reffs) = stopped_u_item.get_reffs()
                && stopped_reffs.contains(stopped_espec.effect_rid)
                && is_any_in_effective_range(ctx, calc, stopper_especs.copied(), stopped_espec.item_uid)
                && !opts.kfs_items.contains(&stopped_espec.item_uid)
            {
                return false;
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_effect_stopper_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValEffectStopperIssue> {
        let mut items = RMap::new();
        for (&stopped_espec, stopper_especs) in self.stopped_effects.iter() {
            let stopped_u_item = ctx.u_data.items.get(stopped_espec.item_uid);
            if let Some(stopped_reffs) = stopped_u_item.get_reffs()
                && stopped_reffs.contains(stopped_espec.effect_rid)
                && is_any_in_effective_range(ctx, calc, stopper_especs.copied(), stopped_espec.item_uid)
                && !opts.kfs_items.contains(&stopped_espec.item_uid)
            {
                let item_id = ctx.u_data.items.get_id_by_uid(stopped_espec.item_uid);
                let effect_aid = ctx.u_data.get_rd().get_effect_by_rid(stopped_espec.effect_rid).aid;
                items
                    .entry(item_id)
                    .or_insert_with(Vec::new)
                    .push(EffectId::from_aid(effect_aid));
            }
        }
        match items.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValEffectStopperIssue {
                items: items
                    .into_iter()
                    .map(|(item_id, effect_ids)| ValEffectStopperItemInfo { item_id, effect_ids })
                    .collect(),
            }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Returns true if any of projectors is in range to block target effect
fn is_any_in_effective_range(
    ctx: &SvcCtx,
    calc: &mut Calc,
    stopper_especs: impl Iterator<Item = EffectSpec>,
    stopped_item_uid: UItemId,
) -> bool {
    for stopper_espec in stopper_especs {
        match funcs::get_espec_proj_mult(ctx, calc, stopper_espec, stopped_item_uid, StatCritOptions::default()) {
            Some(PValue::ZERO) => (),
            _ => return true,
        }
    }
    false
}
