use super::{
    shared::{AggrPartData, AggrPartDataTail, get_cycle_tail_duration, get_item_ship_limit},
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    Count, PValue,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectLocalOpcSpec},
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView, ItemWithoutCharge},
        cycle::{Chargedness, CycleDataFull, GetMainDuration},
        output::Output,
    },
    ud::UItemId,
    util::LibConverter,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Data which stays the same through local effect cycles
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(super) struct AggrLocalInvData<I> {
    // Fields are private intentionally; they are supposed to be processed to get an output usable
    // elsewhere
    output: Output<I>,
    instance_limit: Option<PValue>,
}
impl<I> AggrLocalInvData<I> {
    #[inline]
    fn try_make<V, BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        effect: &REffect,
        ospec: &REffectLocalOpcSpec<BG>,
        base_xargs: BG::XArgs,
    ) -> Option<Self>
    where
        V: CalcItemView,
        I: HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        let output = ospec.base.get(ctx, calc, view, effect, base_xargs)?;
        if !output.has_impact() || output.get_instance_count() == Count::ZERO {
            return None;
        }
        Some(AggrLocalInvData {
            output,
            instance_limit: get_item_ship_limit(ctx, calc, view.get_item_uid(), ospec.limit_attr_rid),
        })
    }
    fn without_impact(mut self) -> Self
    where
        I: Copy + std::ops::MulAssign<PValue>,
    {
        self.output.instance_mul_assign(PValue::ZERO);
        self
    }
}

/// Regular data, and data for cycles after item ran out of charges, if there are any.
pub(super) struct AggrLocalInvDatas<I> {
    regular: AggrLocalInvData<I>,
    uncharged: Option<AggrLocalInvData<I>>,
}
impl<I> AggrLocalInvDatas<I> {
    #[inline]
    pub(super) fn try_make<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        is_running_out: bool,
        ospec: &REffectLocalOpcSpec<BG>,
        base_xargs: BG::XArgs,
    ) -> Option<Self>
    where
        I: Copy + std::ops::MulAssign<PValue> + HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        if is_running_out {
            return Self::try_make_with_uncharged(ctx, calc, item_uid, effect, ospec, base_xargs);
        }
        Some(Self {
            regular: AggrLocalInvData::try_make(ctx, calc, item_uid, effect, ospec, base_xargs)?,
            uncharged: None,
        })
    }
    #[cold]
    #[inline(never)]
    fn try_make_with_uncharged<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        ospec: &REffectLocalOpcSpec<BG>,
        base_xargs: BG::XArgs,
    ) -> Option<Self>
    where
        I: Copy + std::ops::MulAssign<PValue> + HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        let regular = AggrLocalInvData::try_make(ctx, calc, item_uid, effect, ospec, base_xargs);
        // There can be cycles after charges ran out only if there is a charge
        let view = ItemWithoutCharge::try_new(ctx, item_uid).unwrap();
        let uncharged = AggrLocalInvData::try_make(ctx, calc, view, effect, ospec, base_xargs);
        // One of those having no impact does not mean the other has none
        let (regular, uncharged) = match (regular, uncharged) {
            (Some(regular), Some(uncharged)) => (regular, uncharged),
            (Some(regular), None) => (regular, regular.without_impact()),
            (None, Some(uncharged)) => (uncharged.without_impact(), uncharged),
            (None, None) => return None,
        };
        Some(Self {
            regular,
            uncharged: Some(uncharged),
        })
    }
    fn get_inv_data(&self, chargedness: Chargedness) -> &AggrLocalInvData<I> {
        match &self.uncharged {
            Some(uncharged) if chargedness.is_ran_out() => uncharged,
            _ => &self.regular,
        }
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
    inv_local: &'i AggrLocalInvDatas<I>,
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
        inv_local: &'i AggrLocalInvDatas<I>,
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
    inv_local: &AggrLocalInvDatas<I>,
    chargedness: Chargedness,
) -> Output<I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceLimit,
{
    let inv_local = inv_local.get_inv_data(chargedness);
    let mut output = inv_local.output;
    // Chargedness
    if let Some(charge_mult_getter) = ospec.charge_mult
        && let Chargedness::Charged(chargedness) = chargedness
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
