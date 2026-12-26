use super::{
    accum::{SeqAccum, SeqInstanceAccum},
    local_shared::{AggrLocalInvDatas, LocalConverter},
    shared_clip::{aclip_process_both_for_cseq_hard_dt, aclip_process_both_for_cseq_regular},
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    PValue,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectLocalOpcSpec},
    svc::{
        SvcCtx,
        calc::Calc,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
    },
    ud::UItemId,
};

/// Local effects, considers only part of sequence until charges are out.
pub(in crate::svc::vast) fn aggr_local_clip<BG, BX, I, IA>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectLocalOpcSpec<BG>,
    base_xargs: BX,
    accum: SeqAccum<IA>,
) -> Option<SeqAccum<IA>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    let is_running_out = cseq.is_running_out_of_charges();
    let inv_local = AggrLocalInvDatas::try_make(ctx, calc, item_uid, effect, is_running_out, ospec, base_xargs)?;
    let converter = LocalConverter::new(ctx, calc, item_uid, ospec, &inv_local);
    match cseq.get_hard_dt_seq() {
        Some(hard_dt_cseq) => aclip_process_both_for_cseq_hard_dt(hard_dt_cseq, None, accum, converter),
        None => aclip_process_both_for_cseq_regular(cseq, None, accum, converter),
    }
}
