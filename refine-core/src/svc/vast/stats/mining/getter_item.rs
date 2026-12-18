use crate::{
    PValue,
    nd::{NEffectMiningAmount, NEffectMiningOutputGetter, NEffectMiningXargs},
    rd::{REffect, REffectProjOpcSpec},
    stats::{StatCritOptions, StatMining, StatMiningEntry, StatMiningResourceKind, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CseqFull, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::{
            aggr::{SeqAccum, aggr_proj_burst, aggr_proj_looped, aggr_proj_time},
            stats::{StatCycleError, cycle_error::select_stat_cseqs, item_checks::check_drone_module},
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_mps(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> Result<StatMining, IntStatItemError<StatCycleError>> {
        check_drone_module(ctx.u_data, item_uid)?;
        let cycling_options = CyclingOptions::from_time_options(time_options);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options);
        let base_xargs = NEffectMiningXargs { resource_kind };
        let item = ctx.u_data.items.get(item_uid);
        let selected_cseqs = select_stat_cseqs(ctx, item_uid, cseq_map, |effect| {
            match (
                effect
                    .mining_ore
                    .as_ref()
                    .filter(|effect_mining| effect_mining.check(item)),
                effect
                    .mining_ice
                    .as_ref()
                    .filter(|effect_mining| effect_mining.check(item)),
                effect
                    .mining_gas
                    .as_ref()
                    .filter(|effect_mining| effect_mining.check(item)),
            ) {
                (None, None, None) => None,
                effect_minings => Some(effect_minings),
            }
        })?;
        let mut ore = NEffectMiningAmount::new();
        let mut ice = NEffectMiningAmount::new();
        let mut gas = NEffectMiningAmount::new();
        for selected_cseq in selected_cseqs {
            let (ore_mining, ice_mining, gas_mining) = selected_cseq.selected;
            if let Some(effect_mining) = ore_mining {
                ore += get_effect_mps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &effect_mining.ospec,
                    time_options,
                    base_xargs,
                );
            }
            if let Some(effect_mining) = ice_mining {
                ice += get_effect_mps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &effect_mining.ospec,
                    time_options,
                    base_xargs,
                );
            }
            if let Some(effect_mining) = gas_mining {
                gas += get_effect_mps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &effect_mining.ospec,
                    time_options,
                    base_xargs,
                );
            }
        }
        let mps = StatMining {
            ore: StatMiningEntry::from_effect_amount(ore),
            ice: StatMiningEntry::from_effect_amount(ice),
            gas: StatMiningEntry::from_effect_amount(gas),
        };
        Ok(mps)
    }
}

fn get_effect_mps(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    cseq: &CseqFull,
    ospec: &REffectProjOpcSpec<NEffectMiningOutputGetter>,
    time_options: StatTimeOptions,
    base_xargs: NEffectMiningXargs,
) -> NEffectMiningAmount {
    let accum = match time_options {
        StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
            ctx,
            calc,
            item_uid,
            effect,
            cseq,
            ospec,
            base_xargs,
            StatCritOptions::default(),
            None,
            burst_opts.spool,
            SeqAccum::new_stack(),
        ),
        StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
            Some(time) if time > PValue::ZERO => aggr_proj_time(
                ctx,
                calc,
                item_uid,
                effect,
                cseq,
                ospec,
                base_xargs,
                StatCritOptions::default(),
                None,
                SeqAccum::new_stack(),
                time,
            ),
            _ => aggr_proj_looped(
                ctx,
                calc,
                item_uid,
                effect,
                cseq,
                ospec,
                base_xargs,
                StatCritOptions::default(),
                None,
                SeqAccum::new_stack(),
            ),
        },
    };
    match accum {
        Some(accum) => accum.get_per_second(),
        None => NEffectMiningAmount::new(),
    }
}
