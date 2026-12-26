use super::{
    accum::{SeqAccum, SeqInstanceAccum},
    proj_shared::{
        AggrPartDataSpoolTail, AggrProjInvData, AggrProjInvDatas, AggrSpoolInvData, ProjConverter,
        atime_process_output_for_part_infinite_spool, atime_process_output_for_part_limited_spool,
        atime_process_output_for_part_single_spool, process_output_for_lls_cseq_spool_hard_dt,
    },
    shared::{AggrHardDtSimple, AggrPartDataTail, get_tailed_cycle_full_repeat_count},
    shared_time::{
        atime_process_output_for_cseq_regular, atime_process_output_for_ls_cseq_hard_dt,
        get_cutoff_cycle_full_repeat_count,
    },
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    Count, PValue, Value,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectProjOpcSpec},
    stats::StatCritOptions,
    svc::{
        Calc, SvcCtx,
        cycle::{CSeqHardDtFull, CSeqLoopLimSin, CycleDataFull, CycleSeq},
    },
    ud::UItemId,
    util::LibConverter,
};

/// Projected effects, aggregates total output by specified time.
pub(in crate::svc::vast) fn aggr_proj_time<BG, BX, I, IA>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectProjOpcSpec<BG>,
    base_xargs: BX,
    crit_options: StatCritOptions,
    projectee_uid: Option<UItemId>,
    mut accum: SeqAccum<IA>,
    time: PValue,
) -> Option<SeqAccum<IA>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + Eq + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    let is_running_out = cseq.is_running_out_of_charges();
    let inv_datas = AggrProjInvDatas::try_make(
        ctx,
        calc,
        projector_uid,
        effect,
        is_running_out,
        ospec,
        base_xargs,
        crit_options,
        projectee_uid,
    )?;
    let inv_proj = inv_datas.regular;
    let inv_spool = AggrSpoolInvData::try_make(ctx, calc, projector_uid, effect, ospec);
    let mut converter = ProjConverter::new(ctx, calc, projector_uid, ospec, &inv_datas);
    match inv_spool {
        Some(inv_spool) => {
            atime_process_output_for_cseq_spool(cseq, inv_proj, &mut accum.instances, time, inv_spool, &mut converter)
        }
        None => atime_process_output_for_cseq_regular(
            cseq.convert_with_and_optimize(&mut converter),
            inv_proj.chance_mult,
            &mut accum.instances,
            time,
        ),
    }
    accum.time += time;
    Some(accum)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Spool-specific processing (includes hard downtime logic)
////////////////////////////////////////////////////////////////////////////////////////////////////
fn atime_process_output_for_cseq_spool<I, IA, C>(
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    inv_proj: AggrProjInvData<I>,
    accum: &mut IA,
    ptime: PValue,
    inv_spool: AggrSpoolInvData,
    converter: &mut C,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
    C: LibConverter<CycleDataFull, AggrPartDataTail<I>> + LibConverter<CycleDataFull, AggrPartDataSpoolTail>,
{
    match cseq {
        CycleSeq::Lim(inner) => {
            let mut time = ptime.into_value();
            let mut uninterrupted_cycles = Count::ZERO;
            atime_process_output_for_part_limited_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
                inner.repeat_count,
            );
        }
        CycleSeq::LimInf(inner) => {
            let mut time = ptime.into_value();
            let mut uninterrupted_cycles = Count::ZERO;
            atime_process_output_for_part_limited_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.p1_data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
                inner.p1_repeat_count,
            );
            atime_process_output_for_part_infinite_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.p2_data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
            );
        }
        CycleSeq::LimSinInf(inner) => {
            let mut time = ptime.into_value();
            let mut uninterrupted_cycles = Count::ZERO;
            atime_process_output_for_part_limited_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.p1_data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
                inner.p1_repeat_count,
            );
            atime_process_output_for_part_single_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.p2_data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
            );
            atime_process_output_for_part_infinite_spool(
                &inv_proj,
                &inv_spool,
                converter.lib_convert(inner.p3_data),
                accum,
                &mut time,
                &mut uninterrupted_cycles,
            );
        }
        CycleSeq::LoopSin(inner) => match inner.hard_dt {
            // Use non-spool processing in case of a single cycle with hard downtime
            Some(hard_dt) => atime_process_output_for_ls_cseq_hard_dt(
                accum,
                ptime,
                inner.convert_with(converter),
                AggrHardDtSimple::from(hard_dt),
                inv_proj.chance_mult,
            ),
            None => {
                let mut time = ptime.into_value();
                let mut uninterrupted_cycles = Count::ZERO;
                atime_process_output_for_part_infinite_spool(
                    &inv_proj,
                    &inv_spool,
                    converter.lib_convert(inner.data),
                    accum,
                    &mut time,
                    &mut uninterrupted_cycles,
                );
            }
        },
        CycleSeq::LoopLimSin(inner) => match inner.hard_dt {
            Some(hard_dt) => atime_process_output_for_lls_cseq_spool_hard_dt(
                &inner.convert_with(converter),
                AggrHardDtSimple::from(hard_dt),
                &inv_proj,
                &inv_spool,
                accum,
                ptime,
            ),
            None => atime_process_output_for_lls_cseq_spool(
                &inner.convert_with(converter),
                &inv_proj,
                &inv_spool,
                accum,
                ptime,
            ),
        },
    }
}

fn atime_process_output_for_lls_cseq_spool<I, IA>(
    cseq: &CSeqLoopLimSin<AggrPartDataSpoolTail, AggrHardDtSimple>,
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    accum: &mut IA,
    ptime: PValue,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    let mut time = ptime.into_value();
    let mut uninterrupted_cycles = Count::ZERO;
    while time >= Value::ZERO {
        let mut loop_accum = accum.copy_blank();
        let saved_uninterrupted_cycles = uninterrupted_cycles;
        atime_process_output_for_part_limited_spool(
            inv_proj,
            inv_spool,
            cseq.p1_data,
            &mut loop_accum,
            &mut time,
            &mut uninterrupted_cycles,
            cseq.p1_repeat_count,
        );
        atime_process_output_for_part_single_spool(
            inv_proj,
            inv_spool,
            cseq.p2_data,
            &mut loop_accum,
            &mut time,
            &mut uninterrupted_cycles,
        );
        accum.merge(&loop_accum, Count::ONE);
        // We detect if next loop result is going to be the same as previous one by tracking
        // uninterrupted cycle count. If they are the same, then output added by next loop should be
        // the same, provided there is enough time for full loop
        if uninterrupted_cycles == saved_uninterrupted_cycles && time >= Value::ZERO {
            let loop_main_duration = cseq.get_main_duration();
            let loop_tail_duration = cseq.p2_data.cycle_tail_duration;
            let full_repeat_count = get_tailed_cycle_full_repeat_count(time, loop_main_duration, loop_tail_duration);
            // Fast-forward by count of full repeating loops remaining time can fit
            if full_repeat_count > Count::ZERO {
                accum.merge(&loop_accum, full_repeat_count);
                time -= loop_main_duration * full_repeat_count.into_pvalue();
            }
        }
    }
}

fn atime_process_output_for_lls_cseq_spool_hard_dt<I, IA>(
    cseq: &CSeqLoopLimSin<AggrPartDataSpoolTail, AggrHardDtSimple>,
    hard_dt: AggrHardDtSimple,
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    accum: &mut IA,
    ptime: PValue,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    let mut time = ptime.into_value();
    let loop_inner_duration = cseq.get_main_duration();
    let loop_full_duration = loop_inner_duration + hard_dt.duration;
    let loop_full_repeat_count = get_cutoff_cycle_full_repeat_count(time, loop_inner_duration, loop_full_duration);
    // Process full cycles
    if loop_full_repeat_count > Count::ZERO {
        let mut inner_accum = accum.copy_blank();
        process_output_for_lls_cseq_spool_hard_dt(cseq, inv_proj, inv_spool, &mut inner_accum);
        accum.merge(&inner_accum, loop_full_repeat_count);
        time -= loop_full_duration * loop_full_repeat_count.into_pvalue();
    }
    // Process partial cycle
    // Hard downtime resets uninterrupted cycles, so always start from 0
    let mut uninterrupted_cycles = Count::ZERO;
    atime_process_output_for_part_limited_spool(
        inv_proj,
        inv_spool,
        cseq.p1_data,
        accum,
        &mut time,
        &mut uninterrupted_cycles,
        cseq.p1_repeat_count,
    );
    atime_process_output_for_part_single_spool(
        inv_proj,
        inv_spool,
        cseq.p2_data,
        accum,
        &mut time,
        &mut uninterrupted_cycles,
    );
}
