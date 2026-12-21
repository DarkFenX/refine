use super::selected_cseq::SelectedCseq;
use crate::{
    rd::REffect,
    svc::{SvcCtx, cycle::CseqMap},
};

/// Cycle sequences of running effects of the item picked by the selector.
///
/// Effects which cannot cycle are skipped.
pub(in crate::svc) fn select_item_cseqs<'u, 'm, T, F>(
    ctx: &SvcCtx<'u, '_>,
    cseq_map: Option<&'m CseqMap>,
    selector: F,
) -> impl Iterator<Item = SelectedCseq<'u, 'm, T>> + use<'u, 'm, T, F>
where
    F: Fn(&'u REffect) -> Option<T>,
{
    let u_data = ctx.u_data;
    let cseqs = match cseq_map {
        Some(cseq_map) => cseq_map.cseq_slice(),
        None => &[],
    };
    cseqs.iter().filter_map(move |(effect_rid, cseq)| {
        let effect = u_data.get_rd().get_effect_by_rid(*effect_rid);
        selector(effect).map(|selected| SelectedCseq { effect, cseq, selected })
    })
}
