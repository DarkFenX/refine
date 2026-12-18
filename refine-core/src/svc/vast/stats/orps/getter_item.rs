use crate::{
    PValue,
    nd::NEffectGeneralOutputGetter,
    rd::{REffect, REffectProjOpcSpec},
    stats::{StatCritOptions, StatOutReps, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CseqFull, CyclingOptions, get_item_cseq_map},
        err::IntStatItemError,
        vast::{
            aggr::{SeqAccum, aggr_proj_burst, aggr_proj_looped, aggr_proj_time},
            stats::{StatCycleError, cycle_error::select_stat_cseqs, item_checks::check_drone_fighter_module},
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_outgoing_rps(
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<StatOutReps, IntStatItemError<StatCycleError>> {
        check_drone_fighter_module(ctx.u_data, item_uid)?;
        let cycling_options = CyclingOptions::from_time_options(time_options);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options);
        let selected_cseqs = select_stat_cseqs(ctx, item_uid, cseq_map, |effect| {
            match (
                effect.outgoing_shield_rep,
                effect.outgoing_armor_rep,
                effect.outgoing_hull_rep,
            ) {
                (None, None, None) => None,
                ospecs => Some(ospecs),
            }
        })?;
        let mut orps = StatOutReps {
            shield: PValue::ZERO,
            armor: PValue::ZERO,
            hull: PValue::ZERO,
        };
        for selected_cseq in selected_cseqs {
            let (shield_ospec, armor_ospec, hull_ospec) = selected_cseq.selected;
            if let Some(ospec) = shield_ospec {
                orps.shield += get_effect_orps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &ospec,
                    time_options,
                    projectee_uid,
                );
            }
            if let Some(ospec) = armor_ospec {
                orps.armor += get_effect_orps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &ospec,
                    time_options,
                    projectee_uid,
                );
            }
            if let Some(ospec) = hull_ospec {
                orps.hull += get_effect_orps(
                    ctx,
                    calc,
                    item_uid,
                    selected_cseq.effect,
                    selected_cseq.cseq,
                    &ospec,
                    time_options,
                    projectee_uid,
                );
            }
        }
        Ok(orps)
    }
}

fn get_effect_orps(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    cseq: &CseqFull,
    ospec: &REffectProjOpcSpec<NEffectGeneralOutputGetter>,
    time_options: StatTimeOptions,
    projectee_uid: Option<UItemId>,
) -> PValue {
    let accum = match time_options {
        StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
            ctx,
            calc,
            item_uid,
            effect,
            cseq,
            ospec,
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
                effect,
                cseq,
                ospec,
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
                effect,
                cseq,
                ospec,
                (),
                StatCritOptions::default(),
                projectee_uid,
                SeqAccum::new_stack(),
            ),
        },
    };
    match accum {
        Some(accum) => accum.get_per_second(),
        None => PValue::ZERO,
    }
}
