use crate::{
    EffectId, ItemId,
    rd::REffect,
    svc::{
        SvcCtx,
        cycle::{CseqMap, CycleFailure, CycleFailureReason, SelectedCseq, select_item_cseqs},
        err::IntStatItemError,
    },
    ud::{UData, UItemId},
};

#[inline(always)]
pub(in crate::svc::vast::stats) fn select_stat_cseqs<'u, 'm, T, F>(
    ctx: &SvcCtx<'u, '_>,
    item_uid: UItemId,
    cseq_map: Option<&'m CseqMap>,
    selector: F,
) -> Result<impl Iterator<Item = SelectedCseq<'u, 'm, T>> + use<'u, 'm, T, F>, IntStatItemError<StatCycleError>>
where
    F: Fn(&'u REffect) -> Option<T>,
{
    select_item_cseqs(ctx, item_uid, cseq_map, selector)
        .map_err(|failure| IntStatItemError::StatSpecific(StatCycleError::from_failure(failure, ctx.u_data)))
}

#[derive(Copy, Clone, Debug, thiserror::Error)]
#[error("effect {effect_id} of item {item_id} cannot cycle: {reason}")]
pub struct StatCycleError {
    pub item_id: ItemId,
    pub effect_id: EffectId,
    pub reason: StatCycleErrorReason,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug, derive_more::Display)]
pub enum StatCycleErrorReason {
    #[display("effect duration is not available")]
    NoDuration,
    #[display("not enough charges for a cycle")]
    NotEnoughCharges,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl StatCycleError {
    pub(in crate::svc) fn from_failure(failure: CycleFailure, u_data: &UData) -> Self {
        Self {
            item_id: u_data.items.get_id_by_uid(failure.item_uid),
            effect_id: EffectId::from_aid(u_data.r_data.get_effect_by_rid(failure.effect_rid).aid),
            reason: StatCycleErrorReason::from_internal(failure.reason),
        }
    }
}

impl StatCycleErrorReason {
    fn from_internal(internal: CycleFailureReason) -> Self {
        match internal {
            CycleFailureReason::NoDuration => Self::NoDuration,
            CycleFailureReason::NotEnoughCharges => Self::NotEnoughCharges,
        }
    }
}
