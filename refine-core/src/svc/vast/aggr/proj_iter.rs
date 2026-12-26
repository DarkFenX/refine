use super::{
    proj_shared::{AggrProjInvData, AggrProjInvDatas, AggrSpoolInvData, ProjConverter, get_proj_spool_part_str_mult},
    shared_iter::{AggrIterData, AggrIterDataRegular, AggrIterDataSpool, AggrPartDataSpoolIter},
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    PValue, Value,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectProjOpcSpec},
    stats::StatCritOptions,
    svc::{
        Calc, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq, GetMainDuration},
        vast::aggr::proj_shared::get_proj_spool_cycle_output,
    },
    ud::UItemId,
    util::LibConverter,
};

/// Projected effects, iterator over cycles (cycle time + instance iter).
pub(in crate::svc::vast) fn aggr_proj_iter<BG, BX, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector_uid: UItemId,
    effect: &REffect,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectProjOpcSpec<BG>,
    base_xargs: BX,
    crit_options: StatCritOptions,
    projectee_uid: Option<UItemId>,
) -> Option<AggrIterData<I>>
where
    BG: NEffectOutputGetter<Instance = I, XArgs = BX>,
    I: Copy + Eq + std::ops::MulAssign<PValue> + HasImpact + InstanceDuration + InstanceLimit,
{
    let is_running_out = cseq.is_running_out_of_charges();
    let inv_datas = AggrProjInvDatas::try_make(
        ctx,
        calc,
        projector_uid,
        effect,
        is_running_out,
        ospec,
        base_xargs,
        crit_options,
        projectee_uid,
    )?;
    let inv_proj = inv_datas.regular;
    let aggr_iter = match AggrSpoolInvData::try_make(ctx, calc, projector_uid, effect, ospec) {
        Some(inv_spool) => aggr_spool(ctx, calc, projector_uid, cseq, ospec, inv_proj, inv_spool),
        None => aggr_regular(ctx, calc, projector_uid, cseq, ospec, inv_datas),
    };
    Some(aggr_iter)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Non-spool
////////////////////////////////////////////////////////////////////////////////////////////////////
fn aggr_regular<BG, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector_uid: UItemId,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectProjOpcSpec<BG>,
    inv_datas: AggrProjInvDatas<I>,
) -> AggrIterData<I>
where
    BG: NEffectOutputGetter,
    I: Copy + Eq + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    let mut converter = ProjConverter::new(ctx, calc, projector_uid, ospec, &inv_datas);
    let cseq_conv = cseq.convert_with_and_optimize(&mut converter);
    AggrIterData::Regular(AggrIterDataRegular::new(cseq_conv))
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Spool-specific
////////////////////////////////////////////////////////////////////////////////////////////////////
fn aggr_spool<BG, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector_uid: UItemId,
    cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
    ospec: &REffectProjOpcSpec<BG>,
    inv_proj: AggrProjInvData<I>,
    inv_spool: AggrSpoolInvData,
) -> AggrIterData<I>
where
    BG: NEffectOutputGetter,
    I: Copy + Eq + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    let mut converter = ProjConverterSpoolIter::new(ctx, calc, projector_uid, ospec, &inv_proj, &inv_spool);
    let cseq_conv = cseq.convert_with_and_optimize(&mut converter);
    AggrIterData::Spool(AggrIterDataSpool::new(cseq_conv, inv_proj, inv_spool))
}

struct ProjConverterSpoolIter<'sc, 'calc, 'ospec, 'ip, 'is, BG, I>
where
    BG: NEffectOutputGetter,
{
    ctx: &'sc SvcCtx<'sc, 'sc>,
    calc: &'calc mut Calc,
    projector_uid: UItemId,
    ospec: &'ospec REffectProjOpcSpec<BG>,
    inv_proj: &'ip AggrProjInvData<I>,
    inv_spool: &'is AggrSpoolInvData,
}
impl<'sc, 'calc, 'ospec, 'ip, 'is, BG, I> ProjConverterSpoolIter<'sc, 'calc, 'ospec, 'ip, 'is, BG, I>
where
    BG: NEffectOutputGetter,
{
    pub(super) fn new(
        ctx: &'sc SvcCtx<'sc, 'sc>,
        calc: &'calc mut Calc,
        projector_uid: UItemId,
        ospec: &'ospec REffectProjOpcSpec<BG>,
        inv_proj: &'ip AggrProjInvData<I>,
        inv_spool: &'is AggrSpoolInvData,
    ) -> Self {
        Self {
            ctx,
            calc,
            projector_uid,
            ospec,
            inv_proj,
            inv_spool,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartDataSpoolIter<I>> for ProjConverterSpoolIter<'_, '_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartDataSpoolIter<I> {
        let part_str_mult = get_proj_spool_part_str_mult(
            self.ctx,
            self.calc,
            self.projector_uid,
            self.ospec,
            self.inv_proj,
            input.active.chargedness,
        );
        let output_zero_spool = get_proj_spool_cycle_output(self.inv_proj, part_str_mult, Value::ZERO);
        let output_max_spool = get_proj_spool_cycle_output(self.inv_proj, part_str_mult, self.inv_spool.max);
        AggrPartDataSpoolIter {
            cycle_main_duration: input.get_main_duration(),
            interrupt: input.soft_dt.is_some(),
            str_mult: part_str_mult,
            output_zero_spool,
            output_max_spool,
        }
    }
}
