//! Methods here reimplement attribute calculation counterparts to some extent, to provide extended
//! info while not bloating calculation part (since calculation is supposed to be used much more
//! often than modification info fetching).

use super::calce_shared::get_base_attr_value;
use crate::{
    Affector, Modification, Op, SecZone,
    rd::{RAttr, RAttrId},
    svc::{
        SvcCtx,
        calc::{AttrValInfo, Brain, Calc, CalcModInfoAffector, CalcModification, CalcModificationRole, ModAccumInfo},
        err::UItemLoadedError,
    },
    ud::{UItem, UItemId, UUnifiedItemKey},
    util::{RMapVec, ROrdMap, RSet},
};

struct Affection {
    modification: CalcModification,
    affectors: Vec<Affector>,
    is_penalizable: bool,
}

impl Calc {
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Query methods
    ////////////////////////////////////////////////////////////////////////////////////////////////
    pub(in crate::svc) fn iter_item_attr_mods(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        attr_rid: RAttrId,
    ) -> Result<impl ExactSizeIterator<Item = Modification> + use<>, UItemLoadedError> {
        self.get_item_data_with_err(item_uid)?;
        // Only effective infos are exposed, like for the request which covers all attributes
        Ok(self
            .calc_item_attr_info(ctx, item_uid, attr_rid)
            .effective_infos
            .into_iter())
    }
    pub(in crate::svc) fn iter_item_all_mods(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = (RAttrId, Vec<Modification>)> + use<>, UItemLoadedError> {
        let mut info_map = RMapVec::new();
        for attr_rid in self.iter_item_attr_rids(ctx, item_uid)? {
            let attr_info = self.calc_item_attr_info(ctx, item_uid, attr_rid);
            let info_vec = attr_info.effective_infos;
            // Only effective infos are exposed; this can be uncommented to expose filtered ones too
            // info_vec.extend(attr_info.filtered_infos.drain(..));
            if !info_vec.is_empty() {
                info_map.extend_entries(attr_rid, info_vec.into_iter());
            }
        }
        Ok(info_map.into_iter())
    }
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Private methods
    ////////////////////////////////////////////////////////////////////////////////////////////////
    fn iter_item_attr_rids(
        &self,
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<impl ExactSizeIterator<Item = RAttrId> + use<>, UItemLoadedError> {
        let item_attr_data = self.get_item_data_with_err(item_uid)?;
        let base_attrs = &ctx.u_data.items.get(item_uid).get_r_item_flex_data().unwrap().attrs;
        let mut attr_rids = RSet::with_capacity(item_attr_data.len().max(base_attrs.len()));
        for (attr_rid, attr_entry) in item_attr_data.iter() {
            if attr_entry.value.is_some() {
                attr_rids.insert(attr_rid);
            }
        }
        attr_rids.extend(base_attrs.keys().copied());
        Ok(attr_rids.into_iter())
    }
    fn iter_affections(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr_rid: RAttrId,
    ) -> impl Iterator<Item = Affection> {
        // The same order as in the fast path: brain goes first, the rest follow in insertion order,
        // with a later overlapping modification replacing the stored one in place. Combinations of
        // the brain are exposed as modifications they consist of
        let mut brain = Brain::new();
        let mut affs_brain = Vec::new();
        let mut affs_standalone = ROrdMap::new();
        let mut reuse_ckeys = self.reuse.ckeys.take();
        self.std
            .get_mods_for_affectee(&mut reuse_ckeys, item_uid, item, attr_rid, &ctx.u_data.fits);
        for ckey in reuse_ckeys.iter() {
            let cmod = &self.rmods.get_cmod(ctx.rmt(), ckey);
            let Some(val) = cmod.rmod.get_mod_val(self, ctx) else {
                continue;
            };
            let affector_item_cat_id = cmod.rmod.get_affector_cat_id(ctx);
            let mod_role = cmod.rmod.get_modification_role(ctx);
            let modification = CalcModification {
                op: cmod.rmod.body.op,
                val,
                res_mult: self.calc_resist_mult(ctx, cmod),
                proj_mult: self.calc_proj_mult(ctx, cmod),
                aggr_mode: cmod.rmod.body.aggr_mode,
                affector_item_cat_id,
            };
            let affection = Affection {
                modification,
                affectors: cmod
                    .rmod
                    .get_affector_info(ctx)
                    .into_iter()
                    .map(|calc_affector| Affector::from_calc(calc_affector, ctx.u_data))
                    .collect(),
                is_penalizable: matches!(mod_role, CalcModificationRole::Regular(..)),
            };
            match mod_role {
                CalcModificationRole::Brain(source) => {
                    let combo_index = brain.add(source, cmod.rmod.body.affectee_filter, cmod.rmod.body.op, val);
                    affs_brain.push((combo_index, affection));
                }
                CalcModificationRole::Regular(mod_key) => {
                    affs_standalone.insert(mod_key, affection);
                }
            }
        }
        self.reuse.ckeys.put(reuse_ckeys);
        affs_brain
            .into_iter()
            .filter(move |(combo_index, _)| brain.is_applied(*combo_index))
            .map(|(_, affection)| affection)
            .chain(affs_standalone.into_values())
    }
    fn calc_item_attr_info(&mut self, ctx: &SvcCtx, item_uid: UItemId, attr_rid: RAttrId) -> AttrValInfo {
        let item = ctx.u_data.items.get(item_uid);
        let attr = ctx.u_data.get_rd().get_attr_by_rid(attr_rid);
        let base_attr_info = self.calc_item_base_attr_info(ctx, item_uid, item, attr);
        let mut accumulator = ModAccumInfo::new();
        for affection in self.iter_affections(ctx, item_uid, item, attr_rid) {
            accumulator.add_val(
                affection.modification.op,
                affection.modification.val,
                affection.modification.proj_mult,
                affection.modification.res_mult,
                attr.penalizable && affection.is_penalizable,
                affection.modification.affector_item_cat_id,
                affection.modification.aggr_mode,
                affection.affectors,
            );
        }
        let mut l1_attr_info = accumulator.apply_l1_mods(base_attr_info, attr.hig);
        // Lower value limit
        if let Some(limiter_attr_rid) = attr.min_attr_rid
            && let Ok(limiter_val) = self.get_item_attr_rfull(ctx, item_uid, limiter_attr_rid)
            && limiter_val.modified_l1 > l1_attr_info.value
        {
            l1_attr_info.value = limiter_val.modified_l1;
            l1_attr_info.effective_infos.push(Modification {
                op: Op::MinLimit,
                initial_str: limiter_val.modified_l1,
                range_mult: None,
                resist_mult: None,
                stacking_mult: None,
                applied_str: limiter_val.modified_l1,
                affectors: vec![Affector::from_calc(
                    CalcModInfoAffector {
                        item_ukey: UUnifiedItemKey::Item(item_uid),
                        attr_rid: Some(limiter_attr_rid),
                    },
                    ctx.u_data,
                )],
            })
        }
        // Upper value limit
        if let Some(limiter_attr_rid) = attr.max_attr_rid
            && let Ok(limiter_val) = self.get_item_attr_rfull(ctx, item_uid, limiter_attr_rid)
            && limiter_val.modified_l1 < l1_attr_info.value
        {
            l1_attr_info.value = limiter_val.modified_l1;
            l1_attr_info.effective_infos.push(Modification {
                op: Op::MaxLimit,
                initial_str: limiter_val.modified_l1,
                range_mult: None,
                resist_mult: None,
                stacking_mult: None,
                applied_str: limiter_val.modified_l1,
                affectors: vec![Affector::from_calc(
                    CalcModInfoAffector {
                        item_ukey: UUnifiedItemKey::Item(item_uid),
                        attr_rid: Some(limiter_attr_rid),
                    },
                    ctx.u_data,
                )],
            })
        }
        // L2 calculations
        let mut l2_attr_info = accumulator.apply_l2_mods(l1_attr_info);
        if let Some(rounding) = attr.rounding {
            l2_attr_info.value = rounding.round_default(l2_attr_info.value);
        }
        // Custom post-processing functions - since infos are not cached, it's fine to have it here
        match self.attrs.get_item_attr_data(item_uid).unwrap().get(attr_rid) {
            Some(attr_entry) if let Some(postproc) = attr_entry.postproc => {
                postproc.info(self, ctx, item_uid, attr_rid, l2_attr_info)
            }
            _ => l2_attr_info,
        }
    }
    fn calc_item_base_attr_info(&mut self, ctx: &SvcCtx, item_uid: UItemId, item: &UItem, attr: &RAttr) -> AttrValInfo {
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
                let mut base_attr_info = AttrValInfo::new(security_full_val.modified_l1);
                base_attr_info.effective_infos.push(Modification {
                    // Technically this modification is not pre-assignment, it is base value
                    // overwrite (which later will be overwritten by any other pre-assignment
                    // regardless of its value), but pre-assignment is still used in info for
                    // simplicity. In any EVE scenario there is no pre-assignment for this attribute
                    op: Op::BaseAssign,
                    initial_str: security_full_val.modified_l1,
                    range_mult: None,
                    resist_mult: None,
                    stacking_mult: None,
                    applied_str: security_full_val.modified_l1,
                    affectors: vec![Affector::from_calc(
                        CalcModInfoAffector {
                            item_ukey: UUnifiedItemKey::Item(item_uid),
                            attr_rid: Some(security_attr_rid),
                        },
                        ctx.u_data,
                    )],
                });
                return base_attr_info;
            }
        }
        AttrValInfo::new(get_base_attr_value(item, attr))
    }
}
