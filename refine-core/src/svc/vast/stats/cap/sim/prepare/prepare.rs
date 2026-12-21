use dary_heap::QuaternaryHeap;

use super::{
    merge::Merger,
    stagger::{StaggerKey, StatCapSimStaggerInt, process_staggers},
};
use crate::{
    OptionalReload, PValue,
    stats::StatCritOptions,
    svc::{
        Calc, SvcCtx, Vast,
        cycle::{CseqCache, CycleOptionsSim, CyclingOptions, get_item_cseq_map},
        vast::{
            VastFitData,
            aggr::{aggr_local_iter, aggr_proj_iter},
            stats::cap::sim::{
                event::{CapSimEvent, CapSimEventData, CapSimEventInjector},
                shared::Direction,
            },
        },
    },
    ud::UItemId,
    util::{PrefetchPeekable, RMapVec},
};

pub(in crate::svc::vast::stats::cap::sim) fn prepare_events(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    vast: &Vast,
    optional_reloads: Option<OptionalReload>,
    stagger: &StatCapSimStaggerInt,
    nosf_projectee_item_uid: Option<UItemId>,
    fit_data: &VastFitData,
    cap_item_uid: UItemId,
) -> (QuaternaryHeap<CapSimEvent>, Vec<CapSimEvent>) {
    let cycling_options = CyclingOptions::Sim(CycleOptionsSim { optional_reloads, .. });
    let mut merger = Merger::new();
    fill_consumers(cseq_cache, ctx, calc, &mut merger, cycling_options, stagger, fit_data);
    fill_nosfs(
        cseq_cache,
        ctx,
        calc,
        &mut merger,
        cycling_options,
        stagger,
        nosf_projectee_item_uid,
        fit_data,
    );
    fill_incoming_neuts(
        cseq_cache,
        ctx,
        calc,
        &mut merger,
        cycling_options,
        stagger,
        vast,
        cap_item_uid,
    );
    fill_incoming_transfers(
        cseq_cache,
        ctx,
        calc,
        &mut merger,
        cycling_options,
        stagger,
        vast,
        cap_item_uid,
    );
    let mut events = QuaternaryHeap::new();
    merger.into_sim_events(&mut events);
    let mut injector_events = Vec::new();
    fill_injectors(cseq_cache, ctx, calc, &mut injector_events, cycling_options, fit_data);
    (events, injector_events)
}

fn fill_consumers(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    merger: &mut Merger,
    cycling_options: CyclingOptions,
    stagger: &StatCapSimStaggerInt,
    fit_data: &VastFitData,
) {
    let direction = Direction::Loss;
    let mut stagger_map = RMapVec::new();
    for (&item_uid, item_data) in fit_data.cap_consumers.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            let Some(iter_data) = aggr_local_iter(ctx, calc, item_uid, effect, cseq, ospec, ()) else {
                continue;
            };
            match stagger.is_staggered(item_uid) {
                true => stagger_map.add_entry(StaggerKey::new(&iter_data), iter_data),
                false => merger.add_entry(PValue::ZERO, iter_data, direction),
            }
        }
    }
    process_staggers(stagger_map, merger, direction);
}

fn fill_nosfs(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    merger: &mut Merger,
    cycling_options: CyclingOptions,
    stagger: &StatCapSimStaggerInt,
    projectee_item_uid: Option<UItemId>,
    fit_data: &VastFitData,
) {
    let direction = Direction::Gain;
    let mut stagger_map = RMapVec::new();
    for (&nosf_item_uid, item_data) in fit_data.cap_nosfs.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, nosf_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            let Some(iter_data) = aggr_proj_iter(
                ctx,
                calc,
                nosf_item_uid,
                effect,
                cseq,
                ospec,
                (),
                StatCritOptions::default(),
                projectee_item_uid,
            ) else {
                continue;
            };
            match stagger.is_staggered(nosf_item_uid) {
                true => stagger_map.add_entry(StaggerKey::new(&iter_data), iter_data),
                false => merger.add_entry(PValue::ZERO, iter_data, direction),
            }
        }
    }
    process_staggers(stagger_map, merger, direction);
}

fn fill_incoming_neuts(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    merger: &mut Merger,
    cycling_options: CyclingOptions,
    stagger: &StatCapSimStaggerInt,
    vast: &Vast,
    cap_item_uid: UItemId,
) {
    let Some(neut_data) = vast.in_neuts.get_l1(&cap_item_uid) else {
        return;
    };
    let direction = Direction::Loss;
    let mut stagger_map = RMapVec::new();
    for (&neut_item_uid, item_data) in neut_data.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, neut_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            let Some(iter_data) = aggr_proj_iter(
                ctx,
                calc,
                neut_item_uid,
                effect,
                cseq,
                ospec,
                (),
                StatCritOptions::default(),
                Some(cap_item_uid),
            ) else {
                continue;
            };
            match stagger.is_staggered(neut_item_uid) {
                true => stagger_map.add_entry(StaggerKey::new(&iter_data), iter_data),
                false => merger.add_entry(PValue::ZERO, iter_data, direction),
            }
        }
    }
    process_staggers(stagger_map, merger, direction);
}

fn fill_incoming_transfers(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    merger: &mut Merger,
    cycling_options: CyclingOptions,
    stagger: &StatCapSimStaggerInt,
    vast: &Vast,
    cap_item_uid: UItemId,
) {
    let Some(transfer_data) = vast.in_cap.get_l1(&cap_item_uid) else {
        return;
    };
    let direction = Direction::Gain;
    let mut stagger_map = RMapVec::new();
    for (&transfer_item_uid, item_data) in transfer_data.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, transfer_item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            let Some(iter_data) = aggr_proj_iter(
                ctx,
                calc,
                transfer_item_uid,
                effect,
                cseq,
                ospec,
                (),
                StatCritOptions::default(),
                Some(cap_item_uid),
            ) else {
                continue;
            };
            match stagger.is_staggered(transfer_item_uid) {
                true => stagger_map.add_entry(StaggerKey::new(&iter_data), iter_data),
                false => merger.add_entry(PValue::ZERO, iter_data, direction),
            }
        }
    }
    process_staggers(stagger_map, merger, direction);
}

fn fill_injectors(
    cseq_cache: &mut CseqCache,
    ctx: &SvcCtx,
    calc: &mut Calc,
    injector_events: &mut Vec<CapSimEvent>,
    cycling_options: CyclingOptions,
    fit_data: &VastFitData,
) {
    for (&item_uid, item_data) in fit_data.cap_injects.iter() {
        let Some(cseq_map) = get_item_cseq_map(cseq_cache, ctx, calc, item_uid, cycling_options) else {
            continue;
        };
        for (&effect_rid, ospec) in item_data.iter() {
            let Some(cseq) = cseq_map.cseq_get(effect_rid) else {
                continue;
            };
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            let Some(iter_data) = aggr_local_iter(ctx, calc, item_uid, effect, cseq, ospec, ()) else {
                continue;
            };
            injector_events.push(CapSimEvent::new(
                PValue::ZERO,
                CapSimEventData::InjectorReady(Box::new(CapSimEventInjector {
                    cycle_iter: PrefetchPeekable::new(iter_data.iter()),
                })),
            ));
        }
    }
}
