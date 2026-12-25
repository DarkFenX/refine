use std::iter::once;

use super::{
    breacher::{AppliedBreacherAccum, BreacherAccum, RegularBreacherAccum},
    shared::add_normal_dmg,
};
use crate::{
    PValue,
    stats::{
        StatCritOptions, StatDmg, StatDmgApplied, StatDmgEntry, StatDmgEntryApplied, StatDmgItemKinds, StatTimeOptions,
    },
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        vast::{
            VastFitData,
            merged_items::{MergedItemsCache, MergedItemsKey},
        },
    },
    ud::{UData, UFitId, UItem, UItemId, UPhysics},
    util::DmgKinds,
};

impl Vast {
    pub(in crate::svc) fn get_stat_fits_dmg_raw(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
    ) -> StatDmg {
        let mut dps_normal = DmgKinds::default();
        let mut volley_normal = DmgKinds::default();
        let mut breacher_accum = RegularBreacherAccum::new();
        self.fill_stat_fits_dmg(
            cseq_cache,
            merged_items_cache,
            ctx,
            calc,
            &mut dps_normal,
            &mut volley_normal,
            &mut breacher_accum,
            fit_uids,
            item_kinds,
            time_options,
            crit_options,
            None,
        );
        let (dps_breacher, volley_breacher) = breacher_accum.get_dps_and_volley(time_options);
        StatDmg {
            dps: StatDmgEntry::from_dmgs(dps_normal, dps_breacher),
            volley: StatDmgEntry::from_dmgs(volley_normal, volley_breacher),
        }
    }
    pub(in crate::svc) fn get_stat_fits_dmg_applied(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        projectee_uid: UItemId,
    ) -> StatDmgApplied {
        let mut dps_normal = DmgKinds::default();
        let mut volley_normal = DmgKinds::default();
        let mut breacher_accum = AppliedBreacherAccum::new(crit_options, projectee_uid);
        self.fill_stat_fits_dmg(
            cseq_cache,
            merged_items_cache,
            ctx,
            calc,
            &mut dps_normal,
            &mut volley_normal,
            &mut breacher_accum,
            fit_uids,
            item_kinds,
            time_options,
            crit_options,
            Some(projectee_uid),
        );
        let (dps_breacher, volley_breacher) = breacher_accum.get_dps_and_volley(time_options);
        StatDmgApplied {
            dps: StatDmgEntryApplied::from_dmgs(dps_normal, dps_breacher),
            volley: StatDmgEntryApplied::from_dmgs(volley_normal, volley_breacher),
        }
    }
    pub(in crate::svc) fn get_stat_fit_dmg_raw(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uid: UFitId,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
    ) -> StatDmg {
        self.get_stat_fits_dmg_raw(
            cseq_cache,
            merged_items_cache,
            ctx,
            calc,
            once(fit_uid),
            item_kinds,
            time_options,
            crit_options,
        )
    }
    pub(in crate::svc) fn get_stat_fit_dmg_applied(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uid: UFitId,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        projectee_uid: UItemId,
    ) -> StatDmgApplied {
        self.get_stat_fits_dmg_applied(
            cseq_cache,
            merged_items_cache,
            ctx,
            calc,
            once(fit_uid),
            item_kinds,
            time_options,
            crit_options,
            projectee_uid,
        )
    }
    fn fill_stat_fits_dmg<I, B>(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        dps_normal: &mut DmgKinds<PValue>,
        volley_normal: &mut DmgKinds<PValue>,
        breacher_accum: &mut B,
        fit_uids: I,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        projectee_uid: Option<UItemId>,
    ) where
        I: Iterator<Item = UFitId>,
        B: BreacherAccum,
    {
        let cycling_options = CyclingOptions::from_time_options(time_options);
        for fit_uid in fit_uids {
            let fit_data = self.get_fit_data(fit_uid);
            fit_data.fill_stat_dmg_normal(
                cseq_cache,
                merged_items_cache,
                ctx,
                calc,
                fit_uid,
                dps_normal,
                volley_normal,
                item_kinds,
                time_options,
                crit_options,
                cycling_options,
                projectee_uid,
            );
            fit_data.fill_stat_dmg_breacher(cseq_cache, ctx, calc, breacher_accum, item_kinds, cycling_options);
        }
    }
}

impl VastFitData {
    fn fill_stat_dmg_normal(
        &self,
        cseq_cache: &mut CseqCache,
        merged_items_cache: &mut MergedItemsCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uid: UFitId,
        dps_normal: &mut DmgKinds<PValue>,
        volley_normal: &mut DmgKinds<PValue>,
        item_kinds: StatDmgItemKinds,
        time_options: StatTimeOptions,
        crit_options: StatCritOptions,
        cycling_options: CyclingOptions,
        projectee_uid: Option<UItemId>,
    ) {
        let merged_items = merged_items_cache.dmg_normal.get_or_fill(
            MergedItemsKey {
                fit_uid,
                is_applied: projectee_uid.is_some(),
            },
            ctx,
            calc,
            self.dmg_normal.iter().map(|(&item_uid, _)| item_uid),
            |item| can_merge_with_twins(ctx.u_data, item, projectee_uid),
        );
        for merged_item in merged_items.iter() {
            let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, merged_item.item_uid, cycling_options) else {
                continue;
            };
            let Some(item_data) = self.dmg_normal.get_l1(&merged_item.item_uid) else {
                continue;
            };
            let item = ctx.u_data.items.get(merged_item.item_uid);
            let mut item_dps_normal = DmgKinds::default();
            let mut item_volley_normal = DmgKinds::default();
            for (&effect_rid, ospec) in item_data.iter() {
                let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
                if !item_kinds.resolve(item, effect) {
                    continue;
                }
                let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                    continue;
                };
                add_normal_dmg(
                    ctx,
                    calc,
                    &mut item_dps_normal,
                    &mut item_volley_normal,
                    merged_item.item_uid,
                    effect,
                    cseq,
                    ospec,
                    time_options,
                    crit_options,
                    projectee_uid,
                );
            }
            let item_count = PValue::from_usize(merged_item.item_count);
            *dps_normal += item_dps_normal * item_count;
            *volley_normal += item_volley_normal * item_count;
        }
    }
    fn fill_stat_dmg_breacher<B>(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        breacher_accum: &mut B,
        item_kinds: StatDmgItemKinds,
        cycling_options: CyclingOptions,
    ) where
        B: BreacherAccum,
    {
        for (&item_uid, item_data) in self.dmg_breacher.iter() {
            let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
                continue;
            };
            let item = ctx.u_data.items.get(item_uid);
            for (&effect_rid, ospec) in item_data.iter() {
                let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
                if !item_kinds.resolve(item, effect) {
                    continue;
                }
                let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                    continue;
                };
                breacher_accum.add(ctx, calc, item_uid, effect, cseq, ospec);
            }
        }
    }
}

// Twins have the same attribute values, but there are other things which affect damage
fn can_merge_with_twins(u_data: &UData, item: &UItem, projectee_uid: Option<UItemId>) -> bool {
    let cycling_item = match item {
        UItem::Autocharge(autocharge) => u_data.items.get(autocharge.get_cont_item_uid()),
        UItem::Charge(charge) => u_data.items.get(charge.get_cont_item_uid()),
        _ => item,
    };
    if cycling_item.get_spool_override().is_some()
        || cycling_item.get_optional_reload_override().is_some()
        || cycling_item.get_rearm_minion_override().is_some()
    {
        return false;
    }
    // Position and speed matter only when damage is applied to something
    projectee_uid.is_none()
        || (cycling_item
            .get_direct_physics()
            .is_none_or(|v| *v == UPhysics::default())
            && !matches!(item.get_npc_prop_override(), Some(Some(..))))
}
