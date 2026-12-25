use super::{
    shared::{AggrPartData, AggrPartDataTail, get_cycle_tail_duration, get_item_ship_limit},
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    Count, PValue, UnitInterval,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectLocalOpcSpec},
    svc::{
        SvcCtx,
        calc::Calc,
        cycle::{CycleDataFull, GetMainDuration},
        output::Output,
    },
    ud::UItemId,
    util::LibConverter,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Data which stays the same through local effect cycles
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) struct AggrLocalInvData<I> {
    // Fields are private intentionally; they are supposed to be processed to get an output usable
    // elsewhere
    output: Output<I>,
    output_uncharged: Option<Output<I>>,
    instance_limit: Option<PValue>,
}
impl<I> AggrLocalInvData<I> {
    #[inline]
    pub(super) fn try_make<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        ospec: &REffectLocalOpcSpec<BG>,
        base_xargs: BG::XArgs,
    ) -> Option<Self>
    where
        I: HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        let output = ospec.base.get(ctx, calc, item_uid, effect, base_xargs)?;
        let output_uncharged = match ospec.base_uncharged {
            Some(base_uncharged) => Some(base_uncharged.get(ctx, calc, item_uid, effect, base_xargs)?),
            None => None,
        };
        let has_impact = output.has_impact() || output_uncharged.as_ref().is_some_and(|v| v.has_impact());
        if !has_impact || output.get_instance_count() == Count::ZERO {
            return None;
        }
        Some(AggrLocalInvData {
            output,
            output_uncharged,
            instance_limit: get_item_ship_limit(ctx, calc, item_uid, ospec.limit_attr_rid),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Converter
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) struct LocalConverter<'s, 'c, 'o, 'i, BG, I>
where
    BG: NEffectOutputGetter,
{
    ctx: &'s SvcCtx<'s, 's>,
    calc: &'c mut Calc,
    item_uid: UItemId,
    ospec: &'o REffectLocalOpcSpec<BG>,
    inv_local: &'i AggrLocalInvData<I>,
}
impl<'s, 'c, 'o, 'i, BG, I> LocalConverter<'s, 'c, 'o, 'i, BG, I>
where
    BG: NEffectOutputGetter,
{
    pub(super) fn new(
        ctx: &'s SvcCtx<'s, 's>,
        calc: &'c mut Calc,
        item_uid: UItemId,
        ospec: &'o REffectLocalOpcSpec<BG>,
        inv_local: &'i AggrLocalInvData<I>,
    ) -> Self {
        Self {
            ctx,
            calc,
            item_uid,
            ospec,
            inv_local,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartData<I>> for LocalConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartData<I> {
        let output = get_local_output(
            self.ctx,
            self.calc,
            self.item_uid,
            self.ospec,
            self.inv_local,
            input.active.chargedness,
        );
        AggrPartData {
            cycle_main_duration: input.get_main_duration(),
            output,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartDataTail<I>> for LocalConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartDataTail<I> {
        let output = get_local_output(
            self.ctx,
            self.calc,
            self.item_uid,
            self.ospec,
            self.inv_local,
            input.active.chargedness,
        );
        let cycle_main_duration = input.get_main_duration();
        let cycle_tail_duration = get_cycle_tail_duration(cycle_main_duration, output.get_completion_duration());
        AggrPartDataTail {
            cycle_main_duration,
            cycle_tail_duration,
            output,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helper functions
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_local_output<BG, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    ospec: &REffectLocalOpcSpec<BG>,
    inv_local: &AggrLocalInvData<I>,
    chargeness: Option<UnitInterval>,
) -> Output<I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceLimit,
{
    // Chargedness
    let mut output = match inv_local.output_uncharged {
        Some(output_uncharged) if chargeness.is_none() => output_uncharged,
        _ => inv_local.output,
    };
    if let Some(charge_mult_getter) = ospec.charge_mult
        && let Some(chargedness) = chargeness
        && let Some(charge_mult) = charge_mult_getter.get(ctx, calc, item_uid, chargedness)
    {
        output.instance_mul_assign(charge_mult);
    }
    // Limit
    if let Some(limit) = inv_local.instance_limit {
        output.instance_limit(limit);
    }
    output
}
