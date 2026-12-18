use crate::{
    PValue,
    stats::{StatCritOptions, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::{
            aggr::{SeqAccum, aggr_proj_burst, aggr_proj_looped, aggr_proj_time},
            stats::{StatCycleError, cycle_error::select_stat_cseqs, item_checks::check_drone_fighter_module},
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_outgoing_cps(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<PValue, IntStatItemError<StatCycleError>> {
        check_drone_fighter_module(ctx.u_data, item_uid)?;
        let mut ocps = PValue::ZERO;
        let cycling_options = CyclingOptions::from_time_options(time_options);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options);
        let selected_cseqs = select_stat_cseqs(ctx, item_uid, cseq_map, |effect| effect.outgoing_cap)?;
        for selected_cseq in selected_cseqs {
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &selected_cseq.selected,
                    (),
                    StatCritOptions::default(),
                    projectee_uid,
                    burst_opts.spool,
                    SeqAccum::new_stack(),
                ),
                StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                    Some(time) if time > PValue::ZERO => aggr_proj_time(
                        ctx,
                        calc,
                        item_uid,
                        selected_cseq.effect,
                        selected_cseq.cseq,
                        &selected_cseq.selected,
                        (),
                        StatCritOptions::default(),
                        projectee_uid,
                        SeqAccum::new_stack(),
                        time,
                    ),
                    _ => aggr_proj_looped(
                        ctx,
                        calc,
                        item_uid,
                        selected_cseq.effect,
                        selected_cseq.cseq,
                        &selected_cseq.selected,
                        (),
                        StatCritOptions::default(),
                        projectee_uid,
                        SeqAccum::new_stack(),
                    ),
                },
            } {
                ocps += accum.get_per_second();
            }
        }
        Ok(ocps)
    }
}
