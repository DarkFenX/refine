use std::collections::hash_map::Entry;

use smallvec::SmallVec;

use super::calce_shared::get_base_attr_value;
use crate::{
    SecZone, Value,
    ad::AItemCatId,
    num::ValueNiched,
    rd::{RAttr, RAttrId},
    svc::{
        Calc, SvcCtx,
        calc::{
            AggrMode, Brain, BrainSource, CalcAttrVals, CalcModification, CalcModificationRole, CalcOp, CalcValueKind,
            CtxModifier, ModAccumFast, ModSource,
        },
        err::UItemLoadedError,
    },
    ud::{UItem, UItemId, USkillKey},
    util::RMap,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Thin wrappers around core query methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Calc {
    /// - Modified L1 value as an option
    #[inline]
    pub(in crate::svc) fn get_item_attr_ol1(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Option<Value> {
        self.get_item_attr_rfull(ctx, item_uid, attr_rid)
            .ok()
            .map(|v| v.modified_l1)
    }
    /// - Modified L2 value as an option
    #[inline]
    pub(in crate::svc) fn get_item_attr_ol2(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Option<Value> {
        self.get_item_attr_rfull(ctx, item_uid, attr_rid)
            .ok()
            .map(|v| v.modified_l2)
    }
    /// - Optional attribute
    /// - Modified L1 value as an option
    #[inline]
    pub(in crate::svc::calc) fn get_item_oattr_ol1(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
    ) -> Option<Value> {
        self.get_item_attr_rfull(ctx, item_uid, attr_rid?)
            .ok()
            .map(|v| v.modified_l1)
    }
    /// - Optional attribute
    /// - Modified L2 value as an option
    #[inline]
    pub(crate) fn get_item_oattr_ol2(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
    ) -> Option<Value> {
        self.get_item_attr_rfull(ctx, item_uid, attr_rid?)
            .ok()
            .map(|v| v.modified_l2)
    }
    /// - Optional attribute
    /// - Fallback in case of missing attribute argument
    /// - Modified L2 value as an option
    #[inline]
    pub(crate) fn get_item_oattr_afb_ol2(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        match self.get_cached_oattr_val::<{ CalcValueKind::Level2 }>(item_uid, attr_rid) {
            Some(val) => Some(val),
            None => self.get_item_oattr_afb_oval_slow::<{ CalcValueKind::Level2 }>(ctx, item_uid, attr_rid, fallback),
        }
    }
    /// - Optional attribute
    /// - Fallback for all cases
    /// - Modified L1 value
    #[inline]
    pub(crate) fn get_item_oattr_ffb_l1(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Value {
        match self.get_cached_oattr_val::<{ CalcValueKind::Level1 }>(item_uid, attr_rid) {
            Some(val) => val,
            None => self.get_item_oattr_ffb_val_slow::<{ CalcValueKind::Level1 }>(ctx, item_uid, attr_rid, fallback),
        }
    }
    /// - Optional attribute
    /// - Fallback for all cases
    /// - Modified L2 value
    #[inline]
    pub(crate) fn get_item_oattr_ffb_l2(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Value {
        match self.get_cached_oattr_val::<{ CalcValueKind::Level2 }>(item_uid, attr_rid) {
            Some(val) => val,
            None => self.get_item_oattr_ffb_val_slow::<{ CalcValueKind::Level2 }>(ctx, item_uid, attr_rid, fallback),
        }
    }
    /// - Optional item
    /// - Optional attribute
    /// - Fallback for missing attribute argument
    /// - Modified L2 value as an option
    #[inline]
    pub(in crate::svc) fn get_oitem_oattr_afb_ol2(
        &mut self,
        ctx: &SvcCtx,
        item_uid: Option<UItemId>,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        if let Some(item_uid) = item_uid
            && let Some(val) = self.get_cached_oattr_val::<{ CalcValueKind::Level2 }>(item_uid, attr_rid)
        {
            return Some(val);
        }
        self.get_oitem_oattr_afb_ol2_slow(ctx, item_uid, attr_rid, fallback)
    }
    #[cold]
    #[inline(never)]
    fn get_oitem_oattr_afb_ol2_slow(
        &mut self,
        ctx: &SvcCtx,
        item_uid: Option<UItemId>,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        self.get_item_oattr_afb_oval_slow::<{ CalcValueKind::Level2 }>(ctx, item_uid?, attr_rid, fallback)
    }
    /// - Modifiers are filtered
    /// - Optional attribute
    /// - All values as an option
    pub(in crate::svc::calc) fn get_item_oattr_ofull_filtered<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        mod_filter: F,
    ) -> Option<CalcAttrVals>
    where
        F: Fn(&ModSource) -> bool,
    {
        // Not cached, recalculated on every request
        self.checked_calc_filtered_value_and_postproc(ctx, item_uid, attr_rid?, mod_filter)
            .ok()
    }
    /// - Modifiers are filtered
    /// - Optional attribute
    /// - Fallback for all cases
    /// - Modified L2 value
    pub(crate) fn get_item_oattr_ffb_l2_filtered<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        mod_filter: F,
        fallback: Value,
    ) -> Value
    where
        F: Fn(&ModSource) -> bool,
    {
        // Not cached, recalculated on every request
        let Some(attr_rid) = attr_rid else {
            return fallback;
        };
        match self.checked_calc_filtered_value_and_postproc(ctx, item_uid, attr_rid, mod_filter) {
            Ok(full) => full.modified_l2,
            Err(..) => fallback,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////
// Core query methods
////////////////////////////////////////////////////////////////////////////////////////////////
impl Calc {
    #[inline(always)]
    fn get_cached_cval(&self, item_uid: UItemId, attr_rid: RAttrId) -> Option<CalcAttrVals> {
        // Cached value of an attribute which needs no postprocessing. It is inlined into hot
        // callers, which use regular methods for everything else
        let attr_entry = self.attrs.get_item_attr_data(item_uid)?.get(attr_rid)?;
        match attr_entry.postproc {
            Some(..) => None,
            None => attr_entry.value,
        }
    }
    #[inline(always)]
    fn get_cached_oattr_val<const KIND: CalcValueKind>(
        &self,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
    ) -> Option<Value> {
        let cval = self.get_cached_cval(item_uid, attr_rid?)?;
        Some(cval.get_value(KIND))
    }
    #[inline]
    pub(crate) fn get_item_attr_rfull(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<CalcAttrVals, UItemLoadedError> {
        if let Some(cval) = self.get_cached_cval(item_uid, attr_rid) {
            return Ok(cval);
        }
        self.get_item_attr_rfull_slow(ctx, item_uid, attr_rid)
    }
    #[cold]
    #[inline(never)]
    fn get_item_attr_rfull_slow(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<CalcAttrVals, UItemLoadedError> {
        self.get_item_attr_rfull_inner::<true>(ctx, item_uid, attr_rid)
    }
    #[inline(always)]
    fn get_item_attr_rfull_inner<const PP: bool>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<CalcAttrVals, UItemLoadedError> {
        // Cached value, or value calculated and cached on a miss; postprocessed if PP
        let item_attr_data = self.get_item_data_with_err(item_uid)?;
        if let Some(attr_entry) = item_attr_data.get(attr_rid)
            && let Some(cval) = attr_entry.value
        {
            let cval = match attr_entry.postproc {
                Some(postproc) if PP => postproc.fast(self, ctx, item_uid, attr_rid, cval),
                _ => cval,
            };
            return Ok(cval);
        }
        std::hint::cold_path(); // Misses are rare compared to hits
        Ok(self.unchecked_calc_value_cache::<PP>(ctx, item_uid, attr_rid))
    }
    #[cold]
    #[inline(never)]
    fn get_item_oattr_afb_oval_slow<const KIND: CalcValueKind>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        // Slow paths of fallback getters take the same arguments as their fast paths, so that the
        // fast paths do not move arguments around to call them
        match attr_rid {
            Some(attr_rid) => {
                let cval = self.get_item_attr_rfull_inner::<true>(ctx, item_uid, attr_rid).ok()?;
                Some(cval.get_value(KIND))
            }
            // Items which are not loaded get no fallback
            None => self.attrs.get_item_attr_data(item_uid).map(|_| fallback),
        }
    }
    #[cold]
    #[inline(never)]
    fn get_item_oattr_ffb_val_slow<const KIND: CalcValueKind>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Value {
        // Not an unwrap_or on the other slow path in the fast path: callers would keep the fallback
        // alive across the call
        self.get_item_oattr_afb_oval_slow::<KIND>(ctx, item_uid, attr_rid, fallback)
            .unwrap_or(fallback)
    }
    pub(in crate::svc::calc) fn get_item_oattr_ofull_nopp(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: Option<RAttrId>,
    ) -> Option<CalcAttrVals> {
        self.get_item_attr_rfull_inner::<false>(ctx, item_uid, attr_rid?).ok()
    }
    pub(in crate::svc) fn iter_item_attrs_rfull(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = (RAttrId, CalcAttrVals)> + use<>, UItemLoadedError> {
        // Items can have attributes which are not defined on the original EVE item. This happens
        // when something requested an attr value, and it was calculated using base attribute value.
        // Here, we get already calculated attributes, which includes attributes absent on the EVE
        // item
        let item_attr_data = self.get_item_data_with_err(item_uid)?;
        let base_attrs = &ctx.u_data.items.get(item_uid).get_r_item_flex_data().unwrap().attrs;
        let mut cval_map = RMap::with_capacity(item_attr_data.len().max(base_attrs.len()));
        let mut attrs_with_pps = Vec::new();
        for (attr_rid, attr_entry) in item_attr_data.iter() {
            if let Some(cval) = attr_entry.value {
                cval_map.insert(attr_rid, cval);
                if let Some(postproc) = attr_entry.postproc {
                    attrs_with_pps.push((attr_rid, postproc));
                }
            }
        }
        for (attr_rid, postproc) in attrs_with_pps {
            if let Entry::Occupied(mut entry) = cval_map.entry(attr_rid) {
                let cval = *entry.get();
                let cval = postproc.fast(self, ctx, item_uid, attr_rid, cval);
                entry.insert(cval);
            }
        }
        // Calculate & store attributes which are not calculated yet, but are defined on the EVE
        // item. Attribute fetcher handles postprocessing on its own, so no need to do it here
        for &attr_rid in base_attrs.keys() {
            if let Entry::Vacant(entry) = cval_map.entry(attr_rid) {
                match self.get_item_attr_rfull(ctx, item_uid, attr_rid) {
                    Ok(v) => entry.insert(v),
                    _ => continue,
                };
            }
        }
        Ok(cval_map.into_iter())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Some common methods used in query methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Calc {
    fn unchecked_calc_value_cache<const PP: bool>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> CalcAttrVals {
        // This method assumes that item is loaded (= has attr data)
        if self.attrs.can_find_twins(item_uid)
            && let Some(cval) = self.get_twin_cval::<PP>(ctx, item_uid, attr_rid)
        {
            return cval;
        }
        let mut cval = self.calc_item_attr_val(ctx, item_uid, attr_rid, |_| true);
        let item_attr_data = self.attrs.get_item_attr_data_mut(item_uid).unwrap();
        let postproc = item_attr_data.set_value_and_get_postproc(attr_rid, cval);
        if PP && let Some(postproc) = postproc {
            cval = postproc.fast(self, ctx, item_uid, attr_rid, cval);
        }
        cval
    }
    #[inline(never)]
    fn get_twin_cval<const PP: bool>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Option<CalcAttrVals> {
        if !self.attrs.find_twins(ctx.u_data, item_uid) {
            return None;
        }
        let attr_entry = self.attrs.get_item_attr_data(item_uid)?.get(attr_rid)?;
        let cval = attr_entry.value?;
        Some(match attr_entry.postproc {
            Some(postproc) if PP => postproc.fast(self, ctx, item_uid, attr_rid, cval),
            _ => cval,
        })
    }
    fn checked_calc_filtered_value_and_postproc<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
        mod_filter: F,
    ) -> Result<CalcAttrVals, UItemLoadedError>
    where
        F: Fn(&ModSource) -> bool,
    {
        // Unlike neighboring methods, this does not assume item is loaded and checks it
        let postproc = self.get_item_data_with_err(item_uid)?.get_postproc(attr_rid);
        let mut cval = self.calc_item_attr_val(ctx, item_uid, attr_rid, mod_filter);
        if let Some(postproc) = postproc {
            cval = postproc.fast(self, ctx, item_uid, attr_rid, cval);
        }
        Ok(cval)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Low-level fetchers
////////////////////////////////////////////////////////////////////////////////////////////////////
const LINEAR_DEDUP_LIMIT: usize = 24;

impl Calc {
    fn accumulate_modifications<F>(
        &mut self,
        ctx: &SvcCtx,
        accumulator: &mut ModAccumFast,
        item_uid: UItemId,
        item: &UItem,
        attr: &RAttr,
        filter: F,
    ) where
        F: Fn(&ModSource) -> bool,
    {
        let mut brain = Brain::new();
        self.add_skills_to_brain(&mut brain, ctx, item, attr.rid, &filter);
        let mut reuse_ckeys = self.reuse.ckeys.take();
        self.std
            .get_mods_for_affectee(&mut reuse_ckeys, item_uid, item, attr.rid, &ctx.u_data.fits);
        match reuse_ckeys.len() {
            0 => {
                self.reuse.ckeys.put(reuse_ckeys);
                add_brain_to_accum(accumulator, &brain, attr);
            }
            // Use linear deduplication while it is faster
            1..=LINEAR_DEDUP_LIMIT => {
                let mut mods: SmallVec<_, LINEAR_DEDUP_LIMIT> = SmallVec::new();
                for ckey in reuse_ckeys.iter() {
                    let cmod = self.rmods.get_cmod(ctx.rmt(), ckey);
                    if let Some(modification) = self.make_modification(ctx, &cmod, &filter) {
                        match cmod.rmod.get_modification_role(ctx) {
                            CalcModificationRole::Brain(source) => {
                                let affectee_filter = cmod.rmod.body.affectee_filter;
                                brain.add(source, affectee_filter, modification.op, modification.val);
                            }
                            CalcModificationRole::Regular(dedup_key) => match mods
                                .iter_mut()
                                .find(|(stored_dedup_key, _)| *stored_dedup_key == dedup_key)
                            {
                                Some((_, stored_mod)) => *stored_mod = modification,
                                None => mods.push((dedup_key, modification)),
                            },
                        }
                    }
                }
                self.reuse.ckeys.put(reuse_ckeys);
                add_brain_to_accum(accumulator, &brain, attr);
                for (_, modification) in mods.iter() {
                    add_cmod_to_accum(accumulator, modification, attr);
                }
            }
            // Use ordered map deduplication for large sets of modifications; the map keeps
            // insertion order, as linear deduplication does
            _ => {
                let mut reuse_mods = self.reuse.mods.take();
                for ckey in reuse_ckeys.iter() {
                    let cmod = self.rmods.get_cmod(ctx.rmt(), ckey);
                    if let Some(modification) = self.make_modification(ctx, &cmod, &filter) {
                        match cmod.rmod.get_modification_role(ctx) {
                            CalcModificationRole::Brain(source) => {
                                let affectee_filter = cmod.rmod.body.affectee_filter;
                                brain.add(source, affectee_filter, modification.op, modification.val);
                            }
                            CalcModificationRole::Regular(dedup_key) => {
                                reuse_mods.insert(dedup_key, modification);
                            }
                        }
                    }
                }
                self.reuse.ckeys.put(reuse_ckeys);
                add_brain_to_accum(accumulator, &brain, attr);
                for modification in reuse_mods.values() {
                    add_cmod_to_accum(accumulator, modification, attr);
                }
                self.reuse.mods.put(reuse_mods);
            }
        }
    }
    fn add_skills_to_brain<F>(&mut self, brain: &mut Brain, ctx: &SvcCtx, item: &UItem, attr_rid: RAttrId, filter: &F)
    where
        F: Fn(&ModSource) -> bool,
    {
        let Some(fit_uid) = item.get_fit_uid() else {
            return;
        };
        let fit = ctx.u_data.fits.get(fit_uid);
        for template_id in ctx.rmt().get_skill_mods().iter_for_affectee(item, fit, attr_rid) {
            let template = ctx.rmt().get_skill_template(template_id);
            let strength = &template.affector;
            if !filter(&ModSource::Skill(USkillKey::new(fit_uid, strength.type_aid))) {
                continue;
            }
            if let Some(val) = strength.get_strength(self, ctx, fit_uid) {
                let source = BrainSource::Skill(strength.type_aid);
                brain.add(source, template.body.affectee_filter, template.body.op, val);
            }
        }
    }
    pub(super) fn make_modification<F>(
        &mut self,
        ctx: &SvcCtx,
        cmod: &CtxModifier,
        filter: &F,
    ) -> Option<CalcModification>
    where
        F: Fn(&ModSource) -> bool,
    {
        if !filter(&cmod.rmod.get_source()) {
            return None;
        }
        let val = cmod.rmod.get_mod_val(self, ctx)?;
        let affector_item_cat_id = cmod.rmod.get_affector_cat_id(ctx);
        Some(CalcModification {
            op: cmod.rmod.body.op,
            val,
            proj_mult: self.calc_proj_mult(ctx, cmod),
            res_mult: self.calc_resist_mult(ctx, cmod),
            aggr_mode: cmod.rmod.body.aggr_mode,
            affector_item_cat_id,
        })
    }
    pub(in crate::svc::calc) fn calc_item_attr_val<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
        mod_filter: F,
    ) -> CalcAttrVals
    where
        F: Fn(&ModSource) -> bool,
    {
        let item = ctx.u_data.items.get(item_uid);
        let attr = ctx.u_data.get_rd().get_attr_by_rid(attr_rid);
        let base_val = self.calc_item_base_attr_value(ctx, item_uid, item, attr);
        let mut accumulator = self
            .reuse
            .accums
            .take()
            .unwrap_or_else(|| Box::new(ModAccumFast::new()));
        self.accumulate_modifications(ctx, &mut accumulator, item_uid, item, attr, &mod_filter);
        let l1_val = accumulator.apply_l1_mods(base_val, attr.hig);
        let mut l1_val = self.limit_attr_val(ctx, item_uid, attr, l1_val);
        // L2 calculations
        let mut l2_val = accumulator.apply_l2_mods(l1_val);
        // Rounded value is the final one, everything uses it, including modifiers. It is possible
        // to round L1 value, since nothing is applied after it, dev checks ensure that. Optimistic
        // value is stored as L2, since L2 is what gets exposed as the value of an attribute, and
        // optimistic one is preferred there
        if let Some(rounding) = attr.rounding {
            (l2_val, l1_val) = self.round_attr_val(ctx, item_uid, item, attr, rounding, base_val, l1_val, &mod_filter);
        }
        self.reuse.accums.put(Some(accumulator));
        CalcAttrVals {
            base: ValueNiched::from_value(base_val),
            modified_l1: l1_val,
            modified_l2: l2_val,
        }
    }
    #[inline(always)]
    pub(super) fn limit_attr_val(&mut self, ctx: &SvcCtx, item_uid: UItemId, attr: &RAttr, mut val: Value) -> Value {
        // Lower value limit
        if let Some(limiter_attr_rid) = attr.min_attr_rid
            && let Ok(limiter_cval) = self.get_item_attr_rfull(ctx, item_uid, limiter_attr_rid)
        {
            val = Value::max(val, limiter_cval.modified_l1);
        }
        // Upper value limit
        if let Some(limiter_attr_rid) = attr.max_attr_rid
            && let Ok(limiter_cval) = self.get_item_attr_rfull(ctx, item_uid, limiter_attr_rid)
        {
            val = Value::min(val, limiter_cval.modified_l1);
        }
        val
    }
    pub(in crate::svc::calc) fn calc_item_base_attr_value(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr: &RAttr,
    ) -> Value {
        let attr_consts = ctx.ac();
        // Security modifier is a special case - it takes modified value of another attribute as its
        // own base
        if let Some(sec_zone_attr_rid) = attr_consts.security_modifier
            && attr.rid == sec_zone_attr_rid
        {
            let security_attr_rid = match ctx.u_data.sec_zone {
                SecZone::HiSec(..) => attr_consts.hisec_modifier,
                SecZone::LowSec(..) => attr_consts.lowsec_modifier,
                SecZone::NullSec | SecZone::WSpace | SecZone::Hazard => attr_consts.nullsec_modifier,
            };
            if let Some(security_attr_rid) = security_attr_rid
                && let Ok(security_full_val) = self.get_item_attr_rfull(ctx, item_uid, security_attr_rid)
            {
                return security_full_val.modified_l1;
            }
        }
        get_base_attr_value(item, attr)
    }
}

pub(super) fn add_cmod_to_accum(accumulator: &mut ModAccumFast, modification: &CalcModification, attr: &RAttr) {
    accumulator.add_val(
        modification.val,
        modification.op,
        modification.proj_mult,
        modification.res_mult,
        attr.penalizable,
        modification.affector_item_cat_id,
        modification.aggr_mode,
        attr.hig,
    );
}
#[inline(always)]
fn add_brain_to_accum(accumulator: &mut ModAccumFast, brain: &Brain, attr: &RAttr) {
    for modification in brain.iter_applied() {
        add_brain_mod_to_accum(accumulator, modification.op, modification.val, attr);
    }
}
#[inline(always)]
pub(super) fn add_brain_mod_to_accum(accumulator: &mut ModAccumFast, op: CalcOp, val: Value, attr: &RAttr) {
    accumulator.add_val(
        val,
        op,
        None,
        None,
        // Brain is never penalized
        false,
        AItemCatId::SKILL,
        AggrMode::Stack,
        attr.hig,
    );
}
