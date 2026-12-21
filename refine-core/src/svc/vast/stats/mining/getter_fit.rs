use crate::{
    nd::{NEffectMiningAmount, NEffectMiningOutputGetter, NEffectMiningXargs},
    rd::{REffectId, REffectProjOpcSpec},
    stats::{
        StatCritOptions, StatMining, StatMiningEntry, StatMiningItemKinds, StatMiningResourceKind, StatTimeOptions,
    },
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        vast::aggr::{SeqAccum, aggr_proj_by_time_options},
    },
    ud::{UFitId, UItemId},
    util::RMapRMap,
};

impl Vast {
    pub(in crate::svc) fn get_stat_fits_mps(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatMiningItemKinds,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> StatMining {
        let base_xargs = NEffectMiningXargs { resource_kind };
        let mut ore = NEffectMiningAmount::new();
        let mut ice = NEffectMiningAmount::new();
        let mut gas = NEffectMiningAmount::new();
        for fit_uid in fit_uids {
            let fit_data = self.get_fit_data(fit_uid);
            ore += get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_ore,
            );
            ice += get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_ice,
            );
            gas += get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_gas,
            )
        }
        StatMining {
            ore: StatMiningEntry::from_effect_amount(ore),
            ice: StatMiningEntry::from_effect_amount(ice),
            gas: StatMiningEntry::from_effect_amount(gas),
        }
    }
    pub(in crate::svc) fn get_stat_fit_mps(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uid: UFitId,
        item_kinds: StatMiningItemKinds,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> StatMining {
        let fit_data = self.get_fit_data(fit_uid);
        let base_xargs = NEffectMiningXargs { resource_kind };
        StatMining {
            ore: StatMiningEntry::from_effect_amount(get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_ore,
            )),
            ice: StatMiningEntry::from_effect_amount(get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_ice,
            )),
            gas: StatMiningEntry::from_effect_amount(get_mps(
                cseq_cache,
                ctx,
                calc,
                item_kinds,
                time_options,
                base_xargs,
                &fit_data.mining_gas,
            )),
        }
    }
}

fn get_mps(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_kinds: StatMiningItemKinds,
    time_options: StatTimeOptions,
    base_xargs: NEffectMiningXargs,
    fit_data: &RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectMiningOutputGetter>>,
) -> NEffectMiningAmount {
    let mut mps = NEffectMiningAmount::new();
    let cycling_options = CyclingOptions::from_time_options(time_options);
    for (&item_uid, item_data) in fit_data.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        let u_item = ctx.u_data.items.get(item_uid);
        if !item_kinds.resolve(u_item) {
            continue;
        }
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            if let Some(accum) = aggr_proj_by_time_options(
                ctx,
                calc,
                item_uid,
                effect,
                cseq,
                ospec,
                base_xargs,
                StatCritOptions::default(),
                None,
                time_options,
                SeqAccum::new_stack(),
            ) {
                mps += accum.get_per_second();
            }
        }
    }
    mps
}
