use crate::{
    PValue,
    stats::{StatCritOptions, StatItemChargeOptions, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::{
            aggr::{SeqAccum, aggr_proj_burst, aggr_proj_looped, aggr_proj_time},
            stats::{StatCycleError, cycle_error::select_stat_cseqs, item_checks::check_charge_drone_fighter_module},
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_outgoing_nps(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        charge_options: StatItemChargeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<PValue, IntStatItemError<StatCycleError>> {
        check_charge_drone_fighter_module(ctx.u_data, item_uid)?;
        let mut nps = PValue::ZERO;
        let cycling_options = CyclingOptions::from_time_options(time_options);
        let u_item = ctx.u_data.items.get(item_uid);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options);
        let selected_cseqs = select_stat_cseqs(ctx, item_uid, cseq_map, |effect| match &effect.neut {
            Some(neut) if neut.check(u_item, ctx.ac()) => Some(neut.ospec),
            _ => None,
        })?;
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
                nps += accum.get_per_second();
            }
        }
        if charge_options.is_enabled() {
            for charge_uid in u_item.iter_charges() {
                if let Ok(charge_nps) = Self::get_stat_item_outgoing_nps(
                    cseq_cache,
                    ctx,
                    calc,
                    charge_uid,
                    time_options,
                    StatItemChargeOptions::Exclude,
                    projectee_uid,
                ) {
                    nps += charge_nps;
                }
            }
        }
        Ok(nps)
    }
}
