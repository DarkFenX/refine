use crate::{
    EffectId, ItemId,
    rd::{REffect, REffectId},
    svc::{
        Calc, EffectSpec, SvcCtx,
        cycle::{has_fighter_effect_charges, has_module_effect_charges},
        funcs,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UData, UFighter, UItem, UItemId, UModule},
    util::RMap,
    val::{ValFailItemIterator, ValResult},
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
pub struct ValEffectCycleFail {
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValEffectCycleItemInfo>,
}

/// Item and its running effects which cannot cycle.
#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Clone)]
pub struct ValEffectCycleItemInfo {
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub effect_ids: Vec<EffectId>,
}

impl ValFailItemIterator for ValEffectCycleFail {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.items.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations. They are not inlined to keep the function which runs all of them fast
    #[inline(never)]
    pub(in crate::svc::vast::val) fn validate_effect_charges_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.effects_no_charges.is_empty(),
            false => self
                .effects_no_charges
                .keys()
                .all(|item_uid| opts.kfs_items.contains(item_uid)),
        }
    }
    #[inline(never)]
    pub(in crate::svc::vast::val) fn validate_effect_duration_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        self.effects_duration.iter().all(|(espec, &duration_attr_rid)| {
            funcs::is_duration_attr_valid(ctx, calc, espec.item_uid, duration_attr_rid)
                || opts.kfs_items.contains(&espec.item_uid)
        })
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_effect_charges_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValEffectCycleFail> {
        let especs = self
            .effects_no_charges
            .iter()
            .filter(|(item_uid, _)| !opts.kfs_items.contains(item_uid))
            .flat_map(|(&item_uid, effect_rids)| {
                effect_rids.map(move |&effect_rid| EffectSpec::new(item_uid, effect_rid))
            });
        make_result(ctx, especs)
    }
    pub(in crate::svc::vast::val) fn validate_effect_duration_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValEffectCycleFail> {
        let especs = self.effects_duration.iter().filter_map(|(espec, duration_attr_rid)| {
            match opts.kfs_items.contains(&espec.item_uid)
                || funcs::is_duration_attr_valid(ctx, calc, espec.item_uid, *duration_attr_rid)
            {
                true => None,
                false => Some(*espec),
            }
        });
        make_result(ctx, especs)
    }
}

fn make_result(ctx: &SvcCtx, especs: impl Iterator<Item = EffectSpec>) -> ValResult<ValEffectCycleFail> {
    let mut items = RMap::new();
    for espec in especs {
        let effect_aid = ctx.u_data.get_rd().get_effect_by_rid(espec.effect_rid).aid;
        items
            .entry(ctx.u_data.items.get_id_by_uid(espec.item_uid))
            .or_insert_with(Vec::new)
            .push(EffectId::from_aid(effect_aid));
    }
    match items.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValEffectCycleFail {
            items: items
                .into_iter()
                .map(|(item_id, effect_ids)| ValEffectCycleItemInfo { item_id, effect_ids })
                .collect(),
        }),
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
// These should be called only for active effects with duration
impl VastFitData {
    pub(in crate::svc::vast) fn handle_effect_duration_start(&mut self, item_uid: UItemId, effect: &REffect) {
        if let Some(duration_attr_rid) = effect.duration_attr_rid {
            self.effects_duration
                .insert(EffectSpec::new(item_uid, effect.rid), duration_attr_rid);
        }
    }
    pub(in crate::svc::vast) fn handle_effect_duration_stop(&mut self, item_uid: UItemId, effect: &REffect) {
        if effect.duration_attr_rid.is_some() {
            self.effects_duration.remove(&EffectSpec::new(item_uid, effect.rid));
        }
    }
    pub(in crate::svc::vast) fn handle_fighter_effect_charges_start(
        &mut self,
        fighter_uid: UItemId,
        fighter: &UFighter,
        effect_rid: REffectId,
    ) {
        if !has_fighter_effect_charges(fighter, effect_rid) {
            self.effects_no_charges.add_entry(fighter_uid, effect_rid);
        }
    }
    pub(in crate::svc::vast) fn handle_module_effect_charges_start(
        &mut self,
        u_data: &UData,
        module_uid: UItemId,
        module_item: &UItem,
        module: &UModule,
        effect: &REffect,
    ) {
        if effect.charge.is_some() && !has_module_effect_charges(u_data, module_item, module, effect) {
            self.effects_no_charges.add_entry(module_uid, effect.rid);
        }
    }
    pub(in crate::svc::vast) fn handle_effect_charges_stop(&mut self, item_uid: UItemId, effect_rid: REffectId) {
        self.effects_no_charges.remove_entry(item_uid, &effect_rid);
    }
    /// Updates effects which are already running when charges of their module change.
    pub(in crate::svc::vast) fn handle_module_charges_change(
        &mut self,
        u_data: &UData,
        module_uid: UItemId,
        module_item: &UItem,
        module: &UModule,
    ) {
        let Some(effect_rids) = module.get_reffs() else {
            return;
        };
        for effect_rid in effect_rids.iter() {
            let effect = u_data.get_rd().get_effect_by_rid(effect_rid);
            if !effect.is_active_with_duration || effect.charge.is_none() {
                continue;
            }
            match has_module_effect_charges(u_data, module_item, module, effect) {
                true => self.effects_no_charges.remove_entry(module_uid, &effect_rid),
                false => self.effects_no_charges.add_entry(module_uid, effect_rid),
            }
        }
    }
}
