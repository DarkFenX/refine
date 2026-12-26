use super::{
    local_shared::{AggrLocalInvDatas, LocalConverter},
    shared_iter::{AggrIterData, AggrIterDataRegular},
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

/// Local effects, iterator over cycles (cycle time + instance iter).
pub(in crate::svc::vast) fn aggr_local_iter<BG, BX, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectLocalOpcSpec<BG>,
    base_xargs: BX,
) -> Option<AggrIterData<I>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + Eq + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
{
    let is_running_out = cseq.is_running_out_of_charges();
    let inv_local = AggrLocalInvDatas::try_make(ctx, calc, item_uid, effect, is_running_out, ospec, base_xargs)?;
    let mut converter = LocalConverter::new(ctx, calc, item_uid, ospec, &inv_local);
    let cseq_conv = cseq.convert_with_and_optimize(&mut converter);
    Some(AggrIterData::Regular(AggrIterDataRegular::new(cseq_conv)))
}
