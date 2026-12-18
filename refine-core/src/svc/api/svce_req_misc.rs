use itertools::Itertools;

use crate::{
    Count, EffectId, InfCount, ItemSpoolInfo, OptionalReload, SpoolCycleInfo,
    err::basic::{DefaultEffectCycleError, ItemLoadedError},
    svc::{
        Svc, SvcCtx,
        cycle::{
            CSeqHardDtFull, CseqCache, CycleDataFull, CycleOptionsSim, CycleSeq, CyclingOptions, get_item_cseq_map,
            select_item_cseqs,
        },
        spool::ResolvedSpool,
    },
    ud::{UData, UItem, UItemId},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Charged cycle count
////////////////////////////////////////////////////////////////////////////////////////////////////
const CYCLE_COUNT_OPTIONS: CyclingOptions = CyclingOptions::Sim(CycleOptionsSim {
    optional_reloads: Some(OptionalReload::OnEmpty),
    ..
});

impl Svc {
    pub(crate) fn get_item_charged_cycle_count(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<InfCount, ChargedCycleCountGetError> {
        let u_item = u_data.items.get(item_uid);
        let Some(item_rib) = u_item.get_r_item_base() else {
            return Err(ItemLoadedError {
                item_id: u_item.get_item_id(),
            }
            .into());
        };
        let Some(defeff_rid) = item_rib.defeff_rid else {
            return Err(make_defeff_error(u_item));
        };
        let ctx = &SvcCtx::new(u_data, &self.eff_projs);
        let cseq_map = get_item_cseq_map(cseq_cache, ctx, &mut self.calc, item_uid, CYCLE_COUNT_OPTIONS);
        let Ok(mut selected_cseqs) = select_item_cseqs(ctx, item_uid, cseq_map, |effect| {
            (effect.rid == defeff_rid).then_some(())
        }) else {
            return Err(make_defeff_error(u_item));
        };
        let Some(selected_cseq) = selected_cseqs.next() else {
            return Err(make_defeff_error(u_item));
        };
        Ok(get_charged_cycle_count(selected_cseq.cseq))
    }
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum ChargedCycleCountGetError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
    #[error(transparent)]
    DefaultEffectNotCycling(#[from] DefaultEffectCycleError),
}

fn make_defeff_error(u_item: &UItem) -> ChargedCycleCountGetError {
    DefaultEffectCycleError {
        item_id: u_item.get_item_id(),
    }
    .into()
}

fn get_charged_cycle_count(cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>) -> InfCount {
    let mut charged_cycles = Count::ZERO;
    let cycle_parts = cseq.get_parts();
    for cycle_part in cycle_parts.iter() {
        // Current part uncharged means item is empty by this point
        if cycle_part.data.active.chargedness.is_none() {
            return InfCount::Count(charged_cycles);
        }
        let repeat_count = match cycle_part.repeat_count {
            InfCount::Count(repeat_count) => repeat_count,
            // If some of the parts are charged, and they cycle infinitely, item never goes
            // "empty"
            InfCount::Infinite => return InfCount::Infinite,
        };
        charged_cycles += repeat_count;
        // Break sequence only on reloads
        if let Some(soft_dt) = cycle_part.data.soft_dt
            && soft_dt.reasons.reload
        {
            return InfCount::Count(charged_cycles);
        }
    }
    // If we:
    // - didn't bail early
    // - have charged cycles
    // - end of sequence has no hard downtime
    // - sequence is looped
    // Then it is a never-ending sequence of charged cycles
    if cycle_parts.loops && charged_cycles > Count::ZERO && cseq.get_hard_dt().is_none() {
        return InfCount::Infinite;
    }
    InfCount::Count(charged_cycles)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Spool
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Svc {
    pub(crate) fn get_item_spool_info_effective(&mut self, u_data: &UData, item_uid: UItemId) -> Option<ItemSpoolInfo> {
        let u_item = u_data.items.get(item_uid);
        let item_rib = u_item.get_r_item_base()?;
        if !item_rib.has_spool {
            return None;
        }
        let ctx = &SvcCtx::new(u_data, &self.eff_projs);
        let cycles = item_rib
            .effect_rids
            .iter()
            .filter_map(|&effect_rid| {
                let effect = u_data.r_data.get_effect_by_rid(effect_rid);
                let spool_attrs = effect.spool_attr_rids?;
                // TODO: limit by non-interrupted spool cycle count
                let resolved_spool =
                    ResolvedSpool::try_build(ctx, &mut self.calc, item_uid, effect, None, spool_attrs)?;
                Some(SpoolCycleInfo {
                    effect_id: EffectId::from_aid(effect.aid),
                    current: resolved_spool.cycles,
                    max: resolved_spool.cycles_max,
                })
            })
            .collect_vec();
        match cycles.is_empty() {
            true => None,
            false => Some(ItemSpoolInfo {
                setting: u_data.get_item_spool_resolved(item_uid, None),
                cycles,
            }),
        }
    }
}
