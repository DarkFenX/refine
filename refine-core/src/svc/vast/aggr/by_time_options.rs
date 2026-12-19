use super::{
    accum::{SeqAccum, SeqInstanceAccum},
    local_burst::aggr_local_burst,
    local_looped::aggr_local_looped,
    local_time::aggr_local_time,
    proj_burst::aggr_proj_burst,
    proj_looped::aggr_proj_looped,
    proj_time::aggr_proj_time,
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    PValue,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectLocalOpcSpec, REffectProjOpcSpec},
    stats::{StatCritOptions, StatTimeOptions},
    svc::{
        Calc, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
    },
    ud::UItemId,
};

/// Local effects, aggregates output with the aggregator picked by time options.
pub(in crate::svc::vast) fn aggr_local_by_time_options<BG, BX, I, IA>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectLocalOpcSpec<BG>,
    base_xargs: BX,
    time_options: StatTimeOptions,
    accum: SeqAccum<IA>,
) -> Option<SeqAccum<IA>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + Eq + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    match time_options {
        StatTimeOptions::Burst(..) => aggr_local_burst(ctx, calc, item_uid, effect, cseq, ospec, base_xargs, accum),
        StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
            Some(time) if time > PValue::ZERO => {
                aggr_local_time(ctx, calc, item_uid, effect, cseq, ospec, base_xargs, accum, time)
            }
            _ => aggr_local_looped(ctx, calc, item_uid, effect, cseq, ospec, base_xargs, accum),
        },
    }
}

/// Projected effects, aggregates output with the aggregator picked by time options.
pub(in crate::svc::vast) fn aggr_proj_by_time_options<BG, BX, I, IA>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectProjOpcSpec<BG>,
    base_xargs: BX,
    crit_options: StatCritOptions,
    projectee_uid: Option<UItemId>,
    time_options: StatTimeOptions,
    accum: SeqAccum<IA>,
) -> Option<SeqAccum<IA>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + Eq + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    match time_options {
        StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
            ctx,
            calc,
            projector_uid,
            effect,
            cseq,
            ospec,
            base_xargs,
            crit_options,
            projectee_uid,
            burst_opts.spool,
            accum,
        ),
        StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
            Some(time) if time > PValue::ZERO => aggr_proj_time(
                ctx,
                calc,
                projector_uid,
                effect,
                cseq,
                ospec,
                base_xargs,
                crit_options,
                projectee_uid,
                accum,
                time,
            ),
            _ => aggr_proj_looped(
                ctx,
                calc,
                projector_uid,
                effect,
                cseq,
                ospec,
                base_xargs,
                crit_options,
                projectee_uid,
                accum,
            ),
        },
    }
}
