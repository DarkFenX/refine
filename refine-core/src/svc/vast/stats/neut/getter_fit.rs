use crate::{
    PValue,
    nd::NEffectGeneralOutputGetter,
    rd::{REffectId, REffectProjOpcSpec},
    stats::{StatCritOptions, StatNeutItemKinds, StatTimeOptions},
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CyclingOptions, get_item_cseq_map},
        vast::aggr::{SeqAccum, aggr_proj_burst, aggr_proj_looped, aggr_proj_time},
    },
    ud::{UFitId, UItemId},
    util::RMapRMap,
};

impl Vast {
    pub(in crate::svc) fn get_stat_fits_outgoing_nps(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatNeutItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        fit_uids
            .map(|fit_uid| {
                get_nps(
                    cseq_cache,
                    ctx,
                    calc,
                    item_kinds,
                    time_options,
                    projectee_uid,
                    &self.get_fit_data(fit_uid).out_neuts,
                )
            })
            .sum()
    }
    pub(in crate::svc) fn get_stat_fit_outgoing_nps(
        &self,
        cseq_cache: &mut CseqCache,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit_uid: UFitId,
        item_kinds: StatNeutItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        let fit_data = self.get_fit_data(fit_uid);
        get_nps(
            cseq_cache,
            ctx,
            calc,
            item_kinds,
            time_options,
            projectee_uid,
            &fit_data.out_neuts,
        )
    }
}

fn get_nps(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_kinds: StatNeutItemKinds,
    time_options: StatTimeOptions,
    projectee_item_uid: Option<UItemId>,
    fit_data: &RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
) -> PValue {
    let mut nps = PValue::ZERO;
    let cycling_options = CyclingOptions::from_time_options(time_options);
    for (&item_uid, item_data) in fit_data.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let effect = ctx.u_data.r_data.get_effect_by_rid(effect_rid);
            if !item_kinds.resolve(effect) {
                continue;
            }
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            if let Some(accum) = match time_options {
                StatTimeOptions::Burst(burst_opts) => aggr_proj_burst(
                    ctx,
                    calc,
                    item_uid,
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
                        item_uid,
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
                        item_uid,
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
                nps += accum.get_per_second();
            }
        }
    }
    nps
}
