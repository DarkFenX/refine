use super::{
    accum::SeqInstanceAccum,
    shared::{
        AggrHardDtSimple, AggrPartData, AggrPartDataTail, get_cycle_tail_duration, get_item_ship_limit,
        get_tailed_cycle_full_repeat_count,
    },
    traits::{HasImpact, InstanceDuration, InstanceLimit},
};
use crate::{
    Count, PValue, UnitInterval, Value,
    nd::NEffectOutputGetter,
    rd::{REffect, REffectProjOpcSpec},
    stats::StatCritOptions,
    svc::{
        EffectSpec, SvcCtx,
        calc::{Calc, CalcItemView, ItemWithoutCharge},
        cycle::{CSeqLoopLimSin, Chargedness, CycleDataFull, GetMainDuration},
        output::Output,
    },
    ud::UItemId,
    util::LibConverter,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// General data which stays the same through projected effect cycling
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(super) struct AggrProjInvData<I> {
    base_output: Output<I>,
    str_mult: PValue,
    instance_limit: Option<PValue>,
    pub(super) chance_mult: Option<PValue>,
}
impl<I> AggrProjInvData<I> {
    fn try_make<V, BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        effect: &REffect,
        ospec: &REffectProjOpcSpec<BG>,
        base_xargs: BG::XArgs,
        crit_options: StatCritOptions,
        projectee_uid: Option<UItemId>,
    ) -> Option<Self>
    where
        V: CalcItemView,
        I: std::ops::MulAssign<PValue> + HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        let projector_uid = view.get_item_uid();
        let base_output = ospec.base.get(ctx, calc, view, effect, base_xargs)?;
        if !base_output.has_impact() || base_output.get_instance_count() == Count::ZERO {
            return None;
        }
        let mut str_mult = PValue::ONE;
        let mut chance_mult = PValue::ONE;
        let mut instance_limit = get_item_ship_limit(ctx, calc, projector_uid, ospec.local_limit_attr_id);
        match projectee_uid {
            Some(projectee_uid) => {
                let proj_data = ctx.eff_projs.get_or_make_proj_data(
                    ctx.u_data,
                    EffectSpec::new(projector_uid, effect.rid),
                    projectee_uid,
                );
                // Remote limit
                if let Some(remote_limit) = calc.get_item_oattr_ol2(ctx, projectee_uid, ospec.remote_limit_attr_id) {
                    let remote_limit = PValue::from_finite_value_clamped(remote_limit);
                    match instance_limit {
                        Some(local_limit) => instance_limit = Some(local_limit.min(remote_limit)),
                        None => instance_limit = Some(remote_limit),
                    }
                }
                // Strength-modifying projection
                if let Some(proj_mult_getter) = ospec.proj_mult_str {
                    let proj_mult =
                        proj_mult_getter.get_proj_mult(ctx, calc, view, effect, projectee_uid, proj_data, crit_options);
                    if proj_mult == PValue::ZERO {
                        return None;
                    }
                    str_mult *= proj_mult;
                }
                // Chance-modifying projection
                if let Some(proj_mult_getter) = ospec.proj_mult_chance {
                    let proj_mult =
                        proj_mult_getter.get_proj_mult(ctx, calc, view, effect, projectee_uid, proj_data, crit_options);
                    if proj_mult == PValue::ZERO {
                        return None;
                    }
                    chance_mult *= proj_mult;
                }
                // Resists
                if let Some(resist) = ospec.resist {
                    match resist.get_mult_by_projection(ctx, calc, projector_uid, projectee_uid) {
                        Some(UnitInterval::ZERO) => return None,
                        Some(resist_mult) => str_mult *= resist_mult,
                        None => (),
                    }
                }
            }
            None => {
                // Strength-modifying projection
                if let Some(proj_mult_getter) = ospec.proj_mult_str
                    && let Some(non_proj_mult) = proj_mult_getter.get_non_proj_mult(crit_options)
                {
                    if non_proj_mult == PValue::ZERO {
                        return None;
                    }
                    str_mult *= non_proj_mult;
                }
                // Chance-modifying projection
                if let Some(proj_mult_getter) = ospec.proj_mult_chance
                    && let Some(non_proj_mult) = proj_mult_getter.get_non_proj_mult(crit_options)
                {
                    if non_proj_mult == PValue::ZERO {
                        return None;
                    }
                    chance_mult *= non_proj_mult;
                }
            }
        }
        Some(Self {
            base_output,
            str_mult,
            instance_limit,
            chance_mult: process_mult(chance_mult),
        })
    }
    fn without_impact(mut self) -> Self {
        self.str_mult = PValue::ZERO;
        self
    }
}

/// Regular data, and data for cycles after projector ran out of charges, if there are any.
pub(super) struct AggrProjInvDatas<I> {
    pub(super) regular: AggrProjInvData<I>,
    pub(super) uncharged: Option<AggrProjInvData<I>>,
}
impl<I> AggrProjInvDatas<I> {
    #[inline]
    pub(super) fn try_make<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        projector_uid: UItemId,
        effect: &REffect,
        is_running_out: bool,
        ospec: &REffectProjOpcSpec<BG>,
        base_xargs: BG::XArgs,
        crit_options: StatCritOptions,
        projectee_uid: Option<UItemId>,
    ) -> Option<Self>
    where
        I: Copy + std::ops::MulAssign<PValue> + HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        if is_running_out {
            return Self::try_make_with_uncharged(
                ctx,
                calc,
                projector_uid,
                effect,
                ospec,
                base_xargs,
                crit_options,
                projectee_uid,
            );
        }
        Some(Self {
            regular: AggrProjInvData::try_make(
                ctx,
                calc,
                projector_uid,
                effect,
                ospec,
                base_xargs,
                crit_options,
                projectee_uid,
            )?,
            uncharged: None,
        })
    }
    #[cold]
    #[inline(never)]
    fn try_make_with_uncharged<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        projector_uid: UItemId,
        effect: &REffect,
        ospec: &REffectProjOpcSpec<BG>,
        base_xargs: BG::XArgs,
        crit_options: StatCritOptions,
        projectee_uid: Option<UItemId>,
    ) -> Option<Self>
    where
        I: Copy + std::ops::MulAssign<PValue> + HasImpact,
        BG: NEffectOutputGetter<Instance = I>,
    {
        let regular = AggrProjInvData::try_make(
            ctx,
            calc,
            projector_uid,
            effect,
            ospec,
            base_xargs,
            crit_options,
            projectee_uid,
        );
        // There can be cycles after charges ran out only if there is a charge
        let view = ItemWithoutCharge::try_new(ctx, projector_uid).unwrap();
        let uncharged =
            AggrProjInvData::try_make(ctx, calc, view, effect, ospec, base_xargs, crit_options, projectee_uid);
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
    pub(super) fn get_inv_data(&self, chargedness: Chargedness) -> &AggrProjInvData<I> {
        match &self.uncharged {
            Some(uncharged) if chargedness.is_ran_out() => uncharged,
            _ => &self.regular,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Spool-related invariant data
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(super) struct AggrSpoolInvData {
    step: Value,
    pub(super) max: Value,
    pub(super) cycles_to_max: Count,
}
impl AggrSpoolInvData {
    pub(super) fn try_make<BG>(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        ospec: &REffectProjOpcSpec<BG>,
    ) -> Option<Self>
    where
        BG: NEffectOutputGetter,
    {
        if !ospec.spoolable {
            return None;
        }
        let spool_attr_rids = effect.spool_attr_rids?;
        let step = calc.get_item_attr_ol2(ctx, item_uid, spool_attr_rids.step_attr_rid)?;
        if step.abs() < PValue::FLOAT_TOLERANCE {
            return None;
        }
        let max = calc.get_item_attr_ol2(ctx, item_uid, spool_attr_rids.max_attr_rid)?;
        if max.abs() < PValue::FLOAT_TOLERANCE {
            return None;
        }
        let cycles = max / step;
        if cycles.is_sign_negative() {
            return None;
        }
        Some(Self {
            step,
            max,
            cycles_to_max: Count::from_value_ceiled(cycles),
        })
    }
    pub(super) fn calc_cycle_spool(&self, uninterrupted_cycles: Count) -> Value {
        (self.step * uninterrupted_cycles.into_value()).min(self.max)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Projection-specific data containers
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq)]
pub(super) struct AggrPartDataSpool {
    // Active + soft downtime duration combined
    pub(super) cycle_main_duration: PValue,
    pub(super) soft_dt: bool,
    // Includes both invariant str mult and part-specific str mult
    pub(super) str_mult: PValue,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(super) struct AggrPartDataSpoolTail {
    // Active + soft downtime duration combined
    pub(super) cycle_main_duration: PValue,
    /// Active + soft downtime duration, or output completion duration, whichever is longer
    cycle_completion_duration: Value,
    pub(super) cycle_tail_duration: Option<PValue>,
    soft_dt: bool,
    // Includes both invariant str mult and part-specific str mult
    str_mult: PValue,
}
impl GetMainDuration for AggrPartDataSpoolTail {
    fn get_main_duration(&self) -> PValue {
        self.cycle_main_duration
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Converter
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) struct ProjConverter<'sc, 'calc, 'ospec, 'ip, BG, I>
where
    BG: NEffectOutputGetter,
{
    ctx: &'sc SvcCtx<'sc, 'sc>,
    calc: &'calc mut Calc,
    projector_uid: UItemId,
    ospec: &'ospec REffectProjOpcSpec<BG>,
    inv_datas: &'ip AggrProjInvDatas<I>,
}
impl<'sc, 'calc, 'ospec, 'ip, BG, I> ProjConverter<'sc, 'calc, 'ospec, 'ip, BG, I>
where
    BG: NEffectOutputGetter,
{
    pub(super) fn new(
        ctx: &'sc SvcCtx<'sc, 'sc>,
        calc: &'calc mut Calc,
        projector_uid: UItemId,
        ospec: &'ospec REffectProjOpcSpec<BG>,
        inv_datas: &'ip AggrProjInvDatas<I>,
    ) -> Self {
        Self {
            ctx,
            calc,
            projector_uid,
            ospec,
            inv_datas,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartData<I>> for ProjConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartData<I> {
        let inv_proj = self.inv_datas.get_inv_data(input.active.chargedness);
        let output = get_proj_regular_output(
            self.ctx,
            self.calc,
            self.projector_uid,
            self.ospec,
            inv_proj,
            input.active.chargedness,
        );
        AggrPartData {
            cycle_main_duration: input.get_main_duration(),
            output,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartDataTail<I>> for ProjConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartDataTail<I> {
        let inv_proj = self.inv_datas.get_inv_data(input.active.chargedness);
        let output = get_proj_regular_output(
            self.ctx,
            self.calc,
            self.projector_uid,
            self.ospec,
            inv_proj,
            input.active.chargedness,
        );
        let cycle_main_duration = input.get_main_duration();
        AggrPartDataTail {
            cycle_main_duration,
            cycle_tail_duration: get_cycle_tail_duration(cycle_main_duration, output.get_completion_duration()),
            output,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartDataSpool> for ProjConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartDataSpool {
        let inv_proj = self.inv_datas.get_inv_data(input.active.chargedness);
        let str_mult = get_proj_spool_part_str_mult(
            self.ctx,
            self.calc,
            self.projector_uid,
            self.ospec,
            inv_proj,
            input.active.chargedness,
        );
        AggrPartDataSpool {
            cycle_main_duration: input.get_main_duration(),
            soft_dt: input.soft_dt.is_some(),
            str_mult,
        }
    }
}
impl<BG, I> LibConverter<CycleDataFull, AggrPartDataSpoolTail> for ProjConverter<'_, '_, '_, '_, BG, I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
{
    fn lib_convert(&mut self, input: CycleDataFull) -> AggrPartDataSpoolTail {
        let inv_proj = self.inv_datas.get_inv_data(input.active.chargedness);
        let str_mult = get_proj_spool_part_str_mult(
            self.ctx,
            self.calc,
            self.projector_uid,
            self.ospec,
            inv_proj,
            input.active.chargedness,
        );
        let cycle_main_duration = input.get_main_duration();
        let output_completion_duration = inv_proj.base_output.get_completion_duration();
        AggrPartDataSpoolTail {
            cycle_main_duration,
            cycle_completion_duration: cycle_main_duration.max(output_completion_duration).into_value(),
            cycle_tail_duration: get_cycle_tail_duration(cycle_main_duration, output_completion_duration),
            soft_dt: input.soft_dt.is_some(),
            str_mult,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Cseq/part processing functions
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) fn atime_process_output_for_part_single_spool<I, IA>(
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    part_data: AggrPartDataSpoolTail,
    accum: &mut IA,
    time: &mut Value,
    uninterrupted_cycles: &mut Count,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    if *time < Value::ZERO {
        return;
    }
    let cycle_spool = inv_spool.calc_cycle_spool(*uninterrupted_cycles);
    let cycle_output = get_proj_spool_cycle_output(inv_proj, part_data.str_mult, cycle_spool);
    match *time >= part_data.cycle_completion_duration {
        true => accum.add_output_full(&cycle_output, inv_proj.chance_mult, Count::ONE),
        false => accum.add_output_time_limited(&cycle_output, inv_proj.chance_mult, Count::ONE, *time),
    }
    *time -= part_data.cycle_main_duration;
    match part_data.soft_dt {
        true => *uninterrupted_cycles = Count::ZERO,
        false => *uninterrupted_cycles += Count::ONE,
    }
}

pub(super) fn atime_process_output_for_part_limited_spool<I, IA>(
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    part_data: AggrPartDataSpoolTail,
    accum: &mut IA,
    time: &mut Value,
    uninterrupted_cycles: &mut Count,
    mut repeat_limit: Count,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    while *time >= Value::ZERO && repeat_limit > Count::ZERO {
        // Case when spool multiplier does not change for the rest of cycles of current part
        let stable_spool = match part_data.soft_dt {
            // Current cycle is at 0 spool, and we have an interrupt every cycle
            true if *uninterrupted_cycles == Count::ZERO => Some(Value::ZERO),
            // Current cycle is at max spool, and we have no interrupts in cycles of current
            // part
            false if *uninterrupted_cycles >= inv_spool.cycles_to_max => Some(inv_spool.max),
            _ => None,
        };
        if let Some(stable_spool) = stable_spool {
            let full_repeat_count = repeat_limit.min(get_tailed_cycle_full_repeat_count(
                *time,
                part_data.cycle_main_duration,
                part_data.cycle_tail_duration,
            ));
            let cycle_output = get_proj_spool_cycle_output(inv_proj, part_data.str_mult, stable_spool);
            // Full repeats
            if full_repeat_count > Count::ZERO {
                accum.add_output_full(&cycle_output, inv_proj.chance_mult, full_repeat_count);
                *time -= part_data.cycle_main_duration * full_repeat_count.into_pvalue();
                if !part_data.soft_dt {
                    *uninterrupted_cycles += full_repeat_count;
                }
                repeat_limit -= full_repeat_count;
            }
            // Partial repeats
            while *time >= Value::ZERO && repeat_limit > Count::ZERO {
                accum.add_output_time_limited(&cycle_output, inv_proj.chance_mult, Count::ONE, *time);
                *time -= part_data.cycle_main_duration;
                if !part_data.soft_dt {
                    *uninterrupted_cycles += Count::ONE;
                }
                repeat_limit -= Count::ONE;
            }
            return;
        }
        let cycle_spool = inv_spool.calc_cycle_spool(*uninterrupted_cycles);
        let cycle_output = get_proj_spool_cycle_output(inv_proj, part_data.str_mult, cycle_spool);
        match *time >= part_data.cycle_completion_duration {
            true => accum.add_output_full(&cycle_output, inv_proj.chance_mult, Count::ONE),
            false => accum.add_output_time_limited(&cycle_output, inv_proj.chance_mult, Count::ONE, *time),
        }
        *time -= part_data.cycle_main_duration;
        match part_data.soft_dt {
            true => *uninterrupted_cycles = Count::ZERO,
            false => *uninterrupted_cycles += Count::ONE,
        }
        repeat_limit -= Count::ONE;
    }
}

pub(super) fn atime_process_output_for_part_infinite_spool<I, IA>(
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    part_data: AggrPartDataSpoolTail,
    accum: &mut IA,
    time: &mut Value,
    uninterrupted_cycles: &mut Count,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    if *time < Value::ZERO {
        return;
    }
    while *time >= Value::ZERO {
        // Case when spool multiplier does not change for the rest of cycles of current part
        let stable_spool = match part_data.soft_dt {
            // Current cycle is at 0 spool, and we have an interrupt every cycle
            true if *uninterrupted_cycles == Count::ZERO => Some(Value::ZERO),
            // Current cycle is at max spool, and we have no interrupts in cycles of current
            // part
            false if *uninterrupted_cycles >= inv_spool.cycles_to_max => Some(inv_spool.max),
            _ => None,
        };
        if let Some(stable_spool) = stable_spool {
            let full_repeat_count =
                get_tailed_cycle_full_repeat_count(*time, part_data.cycle_main_duration, part_data.cycle_tail_duration);
            let cycle_output = get_proj_spool_cycle_output(inv_proj, part_data.str_mult, stable_spool);
            // Full repeats
            if full_repeat_count > Count::ZERO {
                accum.add_output_full(&cycle_output, inv_proj.chance_mult, full_repeat_count);
                *time -= part_data.cycle_main_duration * full_repeat_count.into_pvalue();
                if !part_data.soft_dt {
                    *uninterrupted_cycles += full_repeat_count;
                }
            }
            // Partial repeats
            while *time >= Value::ZERO {
                accum.add_output_time_limited(&cycle_output, inv_proj.chance_mult, Count::ONE, *time);
                *time -= part_data.cycle_main_duration;
                if !part_data.soft_dt {
                    *uninterrupted_cycles += Count::ONE;
                }
            }
            return;
        }
        // Regular cycle-by-cycle processing
        let cycle_spool = inv_spool.calc_cycle_spool(*uninterrupted_cycles);
        let cycle_output = get_proj_spool_cycle_output(inv_proj, part_data.str_mult, cycle_spool);
        match *time >= part_data.cycle_completion_duration {
            true => accum.add_output_full(&cycle_output, inv_proj.chance_mult, Count::ONE),
            false => accum.add_output_time_limited(&cycle_output, inv_proj.chance_mult, Count::ONE, *time),
        }
        *time -= part_data.cycle_main_duration;
        match part_data.soft_dt {
            true => *uninterrupted_cycles = Count::ZERO,
            false => *uninterrupted_cycles += Count::ONE,
        }
    }
}

pub(super) fn process_output_for_lls_cseq_spool_hard_dt<I, IA>(
    cseq: &CSeqLoopLimSin<AggrPartDataSpoolTail, AggrHardDtSimple>,
    inv_proj: &AggrProjInvData<I>,
    inv_spool: &AggrSpoolInvData,
    accum: &mut IA,
) where
    I: Copy + std::ops::MulAssign<PValue> + InstanceDuration + InstanceLimit,
    IA: SeqInstanceAccum<I>,
{
    // Hard downtime resets uninterrupted cycles, so always start from 0
    let mut uninterrupted_cycles = Count::ZERO;
    atime_process_output_for_part_limited_spool(
        inv_proj,
        inv_spool,
        cseq.p1_data,
        accum,
        &mut cseq.get_main_duration().into_value(),
        &mut uninterrupted_cycles,
        cseq.p1_repeat_count,
    );
    // Tracking time remaining after part 1 would be prone to float calculation errors. Instead,
    // pass active + soft downtime duration as soft limit, since after that hard downtime hits.
    atime_process_output_for_part_single_spool(
        inv_proj,
        inv_spool,
        cseq.p2_data,
        accum,
        &mut cseq.p2_data.cycle_main_duration.into_value(),
        &mut uninterrupted_cycles,
    );
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helper functions
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) fn get_proj_regular_output<BG, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    ospec: &REffectProjOpcSpec<BG>,
    inv_proj: &AggrProjInvData<I>,
    chargedness: Chargedness,
) -> Output<I>
where
    BG: NEffectOutputGetter,
    I: Copy + std::ops::MulAssign<PValue> + InstanceLimit,
{
    let mut output = inv_proj.base_output;
    let mut str_mult = inv_proj.str_mult;
    // Chargedness
    if let Some(charge_mult_getter) = ospec.charge_mult
        && let Chargedness::Charged(chargedness) = chargedness
        && let Some(charge_mult) = charge_mult_getter.get(ctx, calc, item_uid, chargedness)
    {
        str_mult *= charge_mult;
    }
    if str_mult != PValue::ONE {
        output.instance_mul_assign(str_mult);
    }
    // Limit
    if let Some(limit) = inv_proj.instance_limit {
        output.instance_limit(limit);
    }
    output
}

pub(super) fn get_proj_spool_part_str_mult<BG, I>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    ospec: &REffectProjOpcSpec<BG>,
    inv_proj: &AggrProjInvData<I>,
    chargedness: Chargedness,
) -> PValue
where
    BG: NEffectOutputGetter,
{
    let mut str_mult = inv_proj.str_mult;
    // Chargedness
    if let Some(charge_mult_getter) = ospec.charge_mult
        && let Chargedness::Charged(chargedness) = chargedness
        && let Some(charge_mult) = charge_mult_getter.get(ctx, calc, item_uid, chargedness)
    {
        str_mult *= charge_mult;
    }
    str_mult
}

pub(super) fn get_proj_spool_cycle_output<I>(
    inv_proj: &AggrProjInvData<I>,
    mut str_mult: PValue,
    spool_extra_mult: Value,
) -> Output<I>
where
    I: Copy + std::ops::MulAssign<PValue> + InstanceLimit,
{
    let mut output = inv_proj.base_output;
    // Spool
    str_mult *= PValue::from_finite_value_clamped(Value::ONE + spool_extra_mult);
    if str_mult != PValue::ONE {
        output.instance_mul_assign(str_mult);
    }
    // Limit
    if let Some(instance_limit) = inv_proj.instance_limit {
        output.instance_limit(instance_limit);
    }
    output
}

fn process_mult(mult: PValue) -> Option<PValue> {
    match mult {
        PValue::ONE => None,
        v => Some(v),
    }
}
