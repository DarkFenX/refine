use super::option::StatCapDeltaSrcKindsInt;
use crate::{
    PValue, UnitInterval, Value,
    stats::{StatCritOptions, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        calc::ModSource,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::{
            VastFitData,
            aggr::{
                SeqAccum, aggr_local_burst, aggr_local_looped, aggr_local_time, aggr_proj_burst, aggr_proj_looped,
                aggr_proj_time,
            },
            stats::{
                item_checks::check_ship,
                shared::{calc_regen_for_attrs, calc_regen_for_attrs_filtered},
            },
        },
    },
    ud::{UItemId, USkillKey},
    util::RSet,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_cap_delta(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        src_kinds: StatCapDeltaSrcKindsInt,
        time_options: StatTimeOptions,
        excluded_item_uids: &RSet<UItemId>,
        excluded_skill_keys: &RSet<USkillKey>,
    ) -> Result<Value, IntStatItemError<!>> {
        let ship = check_ship(ctx.u_data, item_uid)?;
        let fit_data = self.get_fit_data(ship.get_fit_uid());
        let mut delta = Value::ZERO;
        if let Some(regen_options) = src_kinds.regen {
            delta += get_cap_regen(
                ctx,
                calc,
                item_uid,
                regen_options.cap_perc,
                excluded_item_uids,
                excluded_skill_keys,
            );
        }
        if src_kinds.cap_injectors {
            delta += get_cap_injects(cseq_cache, ctx, calc, time_options, fit_data, excluded_item_uids);
        }
        if let Some(nosfs_options) = src_kinds.nosfs {
            delta += get_nosfs(
                cseq_cache,
                ctx,
                calc,
                time_options,
                nosfs_options.projectee_item_uid,
                fit_data,
                excluded_item_uids,
            );
        }
        if src_kinds.consumers {
            delta -= get_cap_consumed(cseq_cache, ctx, calc, time_options, fit_data, excluded_item_uids);
        }
        if src_kinds.incoming_transfers {
            delta +=
                get_incoming_cap_transfers(cseq_cache, ctx, calc, time_options, item_uid, self, excluded_item_uids);
        }
        if src_kinds.incoming_neuts {
            delta -= get_incoming_neuts(cseq_cache, ctx, calc, time_options, item_uid, self, excluded_item_uids);
        }
        Ok(delta)
    }
}

fn get_cap_regen(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    cap_perc: UnitInterval,
    excluded_item_uids: &RSet<UItemId>,
    excluded_skill_keys: &RSet<USkillKey>,
) -> PValue {
    let attr_consts = ctx.ac();
    match excluded_item_uids.is_empty() && excluded_skill_keys.is_empty() {
        true => calc_regen_for_attrs(
            ctx,
            calc,
            item_uid,
            attr_consts.capacitor_capacity,
            attr_consts.recharge_rate,
            cap_perc,
        ),
        // This one is much less efficient due to never using cached amount/regen values, so use it
        // only when necessary
        false => calc_regen_for_attrs_filtered(
            ctx,
            calc,
            item_uid,
            attr_consts.capacitor_capacity,
            attr_consts.recharge_rate,
            cap_perc,
            |source| match source {
                ModSource::Item(espec) => !excluded_item_uids.contains(&espec.item_uid),
                ModSource::Skill(skill_key) => !excluded_skill_keys.contains(skill_key),
            },
        ),
    }
}

fn get_cap_injects(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    time_options: StatTimeOptions,
    fit_data: &VastFitData,
    excluded_item_uids: &RSet<UItemId>,
) -> PValue {
    let mut cps = PValue::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    for (&item_uid, item_data) in fit_data.cap_injects.iter() {
        if excluded_item_uids.contains(&item_uid) {
            continue;
        }
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(..) => {
                    aggr_local_burst(ctx, calc, item_uid, effect, cseq, ospec, (), SeqAccum::new_stack())
                }
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_local_time(
                        ctx,
                        calc,
                        item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_local_looped(ctx, calc, item_uid, effect, cseq, ospec, (), SeqAccum::new_stack()),
                },
            } {
                cps += accum.get_per_second();
            }
        }
    }
    cps
}

fn get_cap_consumed(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    time_options: StatTimeOptions,
    fit_data: &VastFitData,
    excluded_item_uids: &RSet<UItemId>,
) -> Value {
    let mut cps = Value::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    for (&item_uid, item_data) in fit_data.cap_consumers.iter() {
        if excluded_item_uids.contains(&item_uid) {
            continue;
        }
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(..) => {
                    aggr_local_burst(ctx, calc, item_uid, effect, cseq, ospec, (), SeqAccum::new_stack())
                }
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_local_time(
                        ctx,
                        calc,
                        item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_local_looped(ctx, calc, item_uid, effect, cseq, ospec, (), SeqAccum::new_stack()),
                },
            } {
                cps += accum.get_per_second();
            }
        }
    }
    cps
}

fn get_nosfs(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    time_options: StatTimeOptions,
    projectee_item_uid: Option<UItemId>,
    fit_data: &VastFitData,
    excluded_item_uids: &RSet<UItemId>,
) -> Value {
    let mut cps = Value::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    for (&nosf_item_uid, item_data) in fit_data.cap_nosfs.iter() {
        if excluded_item_uids.contains(&nosf_item_uid) {
            continue;
        }
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, nosf_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
                    ctx,
                    calc,
                    nosf_item_uid,
                    effect,
                    cseq,
                    ospec,
                    (),
                    StatCritOptions::default(),
                    projectee_item_uid,
                    burst_opts.spool,
                    SeqAccum::new_stack(),
                ),
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_proj_time(
                        ctx,
                        calc,
                        nosf_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        projectee_item_uid,
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_proj_looped(
                        ctx,
                        calc,
                        nosf_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        projectee_item_uid,
                        SeqAccum::new_stack(),
                    ),
                },
            } {
                cps += accum.get_per_second();
            }
        }
    }
    cps
}

fn get_incoming_cap_transfers(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    time_options: StatTimeOptions,
    cap_item_uid: UItemId,
    vast: &Vast,
    excluded_item_uids: &RSet<UItemId>,
) -> PValue {
    let mut cps = PValue::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    let Some(transfer_data) = vast.in_cap.get_l1(&cap_item_uid) else {
        return cps;
    };
    for (&transfer_item_uid, item_data) in transfer_data.iter() {
        if excluded_item_uids.contains(&transfer_item_uid) {
            continue;
        }
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, transfer_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
                    ctx,
                    calc,
                    transfer_item_uid,
                    effect,
                    cseq,
                    ospec,
                    (),
                    StatCritOptions::default(),
                    Some(cap_item_uid),
                    burst_opts.spool,
                    SeqAccum::new_stack(),
                ),
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_proj_time(
                        ctx,
                        calc,
                        transfer_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        Some(cap_item_uid),
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_proj_looped(
                        ctx,
                        calc,
                        transfer_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        Some(cap_item_uid),
                        SeqAccum::new_stack(),
                    ),
                },
            } {
                cps += accum.get_per_second();
            }
        }
    }
    cps
}

fn get_incoming_neuts(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    time_options: StatTimeOptions,
    cap_item_uid: UItemId,
    vast: &Vast,
    excluded_item_uids: &RSet<UItemId>,
) -> PValue {
    let mut nps = PValue::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    let Some(neut_data) = vast.in_neuts.get_l1(&cap_item_uid) else {
        return nps;
    };
    for (&neut_item_uid, item_data) in neut_data.iter() {
        if excluded_item_uids.contains(&neut_item_uid) {
            continue;
        }
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, neut_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
                    ctx,
                    calc,
                    neut_item_uid,
                    effect,
                    cseq,
                    ospec,
                    (),
                    StatCritOptions::default(),
                    Some(cap_item_uid),
                    burst_opts.spool,
                    SeqAccum::new_stack(),
                ),
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_proj_time(
                        ctx,
                        calc,
                        neut_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        Some(cap_item_uid),
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_proj_looped(
                        ctx,
                        calc,
                        neut_item_uid,
                        effect,
                        cseq,
                        ospec,
                        (),
                        StatCritOptions::default(),
                        Some(cap_item_uid),
                        SeqAccum::new_stack(),
                    ),
                },
            } {
                nps += accum.get_per_second();
            }
        }
    }
    nps
}
