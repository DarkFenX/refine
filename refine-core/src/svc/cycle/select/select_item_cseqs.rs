use super::{cycle_failure::CycleFailure, selected_cseq::SelectedCseq};
use crate::{
    rd::REffect,
    svc::{SvcCtx, cycle::CseqMap},
    ud::UItemId,
};

/// Cycle sequences of running effects of the item picked by the selector.
///
/// Fails if any picked effect cannot cycle.
pub(in crate::svc) fn select_item_cseqs<'u, 'm, T, F>(
    ctx: &SvcCtx<'u, '_>,
    item_uid: UItemId,
    cseq_map: Option<&'m CseqMap>,
    selector: F,
) -> Result<impl Iterator<Item = SelectedCseq<'u, 'm, T>> + use<'u, 'm, T, F>, CycleFailure>
where
    F: Fn(&'u REffect) -> Option<T>,
{
    let u_data = ctx.u_data;
    if let Some(cseq_map) = cseq_map
        && let Some((effect_rid, reason)) = cseq_map
            .failure_iter()
            .find(|&(effect_rid, _)| selector(u_data.r_data.get_effect_by_rid(effect_rid)).is_some())
    {
        return Err(CycleFailure {
            item_uid,
            effect_rid,
            reason,
        });
    }
    let cseqs = match cseq_map {
        Some(cseq_map) => cseq_map.cseq_slice(),
        None => &[],
    };
    Ok(cseqs.iter().filter_map(move |(effect_rid, cseq)| {
        let effect = u_data.r_data.get_effect_by_rid(*effect_rid);
        selector(effect).map(|selected| SelectedCseq { effect, cseq, selected })
    }))
}
