use crate::{
    Count, PValue, Value,
    nd::NEffectOutputGetter,
    rd::{RAttrId, REffect},
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView},
        output::{Output, OutputComplex, OutputSimple},
    },
    util::DmgKinds,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) enum NEffectDmgOutputGetter {
    Regular,
    MultCharge,
    Delay1,
    Delay2,
    DotDelay,
    // Variants specific to a single effect
    TargetAttack,
    Bomb,
    FtrAbilAttackM,
    FtrAbilMissiles,
    FtrAbilKamikaze,
}
impl NEffectOutputGetter for NEffectDmgOutputGetter {
    type Instance = DmgKinds<PValue>;
    type XArgs = ();

    fn get<V>(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        _effect: &REffect,
        _xargs: Self::XArgs,
    ) -> Option<Output<Self::Instance>>
    where
        V: CalcItemView,
    {
        match self {
            Self::Regular => get_regular(ctx, calc, view),
            Self::MultCharge => get_mult_charge(ctx, calc, view),
            Self::Delay1 => get_delay1(ctx, calc, view),
            Self::Delay2 => get_delay2(ctx, calc, view),
            Self::DotDelay => get_dot_delay(ctx, calc, view),
            // Variants specific to a single effect
            Self::TargetAttack => get_target_attack(ctx, calc, view),
            Self::Bomb => get_bomb(ctx, calc, view),
            Self::FtrAbilAttackM => get_ftr_abil_attack_m(ctx, calc, view),
            Self::FtrAbilMissiles => get_ftr_abil_missiles(ctx, calc, view),
            Self::FtrAbilKamikaze => get_ftr_abil_kamikaze(ctx, calc, view),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter-related private functions
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_regular<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    Some(Output::Simple(OutputSimple {
        instance: get_dmg_values_standard(ctx, calc, view)?,
        delay: PValue::ZERO,
    }))
}

fn get_delay1<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    Some(Output::Simple(OutputSimple {
        instance: get_dmg_values_standard(ctx, calc, view)?,
        delay: PValue::from_finite_value_clamped(
            view.get_oattr_ffb_l2(ctx, calc, ctx.ac().dmg_delay_duration, Value::ZERO) / Value::THOUSAND,
        ),
    }))
}

fn get_delay2<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    Some(Output::Simple(OutputSimple {
        instance: get_dmg_values_standard(ctx, calc, view)?,
        delay: PValue::from_finite_value_clamped(
            view.get_oattr_ffb_l2(ctx, calc, ctx.ac().doomsday_warning_duration, Value::ZERO) / Value::THOUSAND,
        ),
    }))
}

fn get_dot_delay<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let dmg = get_dmg_values_standard(ctx, calc, view)?;
    let delay = PValue::from_finite_value_clamped(
        view.get_oattr_ffb_l2(ctx, calc, ctx.ac().doomsday_warning_duration, Value::ZERO) / Value::THOUSAND,
    );
    if let Some(interval_ms) = view.get_oattr_ol2(ctx, calc, ctx.ac().doomsday_dmg_cycle_time)
        && interval_ms > Value::FLOAT_TOLERANCE
        && let Some(duration_ms) = view.get_oattr_ol2(ctx, calc, ctx.ac().doomsday_dmg_duration)
    {
        let repeats = Count::from_value_trunced(duration_ms / interval_ms);
        if repeats > Count::ONE {
            return Some(Output::Complex(OutputComplex {
                instance: dmg,
                delay,
                repeats,
                interval: PValue::from_finite_value_clamped(interval_ms / Value::THOUSAND),
            }));
        }
    }
    Some(Output::Simple(OutputSimple { instance: dmg, delay }))
}

fn get_mult_charge<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let charge_uid = view.get_charge_uid(ctx)?;
    let dmg_mult = PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, ctx.ac().dmg_mult, Value::ONE));
    let mut dmg = get_dmg_values_standard(ctx, calc, charge_uid)?;
    dmg.em *= dmg_mult;
    dmg.thermal *= dmg_mult;
    dmg.kinetic *= dmg_mult;
    dmg.explosive *= dmg_mult;
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

fn get_target_attack<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let item = ctx.u_data.items.get(view.get_item_uid());
    let dmg_mult = PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, ctx.ac().dmg_mult, Value::ONE));
    let mut dmg = match item.get_r_item_base().unwrap().capacity > PValue::ZERO {
        // If item has capacity but no charge - it is not dealing damage
        true => get_dmg_values_standard(ctx, calc, view.get_charge_uid(ctx)?)?,
        false => get_dmg_values_standard(ctx, calc, view)?,
    };
    dmg.em *= dmg_mult;
    dmg.thermal *= dmg_mult;
    dmg.kinetic *= dmg_mult;
    dmg.explosive *= dmg_mult;
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

/// The only difference from regular getter is that bomb damage can be modified by fighter count
fn get_bomb<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let mut dmg = get_dmg_values_standard(ctx, calc, view)?;
    if let Some(mult) = ctx.u_data.get_charge_mult(view.get_item_uid()) {
        dmg.em *= mult;
        dmg.thermal *= mult;
        dmg.kinetic *= mult;
        dmg.explosive *= mult;
    }
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

fn get_ftr_abil_attack_m<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let mut dmg = get_dmg_values(
        ctx,
        calc,
        view,
        ctx.ac().ftr_abil_atk_missile_dmg_em,
        ctx.ac().ftr_abil_atk_missile_dmg_therm,
        ctx.ac().ftr_abil_atk_missile_dmg_kin,
        ctx.ac().ftr_abil_atk_missile_dmg_expl,
    )?;
    let mut dmg_mult = PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(
        ctx,
        calc,
        ctx.ac().ftr_abil_atk_missile_dmg_mult,
        Value::ONE,
    ));
    if let Ok(u_fighter) = ctx.u_data.items.get(view.get_item_uid()).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        dmg_mult *= count.into_pvalue();
    }
    dmg.em *= dmg_mult;
    dmg.thermal *= dmg_mult;
    dmg.kinetic *= dmg_mult;
    dmg.explosive *= dmg_mult;
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

fn get_ftr_abil_missiles<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let mut dmg = get_dmg_values(
        ctx,
        calc,
        view,
        ctx.ac().ftr_abil_missiles_dmg_em,
        ctx.ac().ftr_abil_missiles_dmg_therm,
        ctx.ac().ftr_abil_missiles_dmg_kin,
        ctx.ac().ftr_abil_missiles_dmg_expl,
    )?;
    let mut dmg_mult = PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(
        ctx,
        calc,
        ctx.ac().ftr_abil_missiles_dmg_mult,
        Value::ONE,
    ));
    if let Ok(u_fighter) = ctx.u_data.items.get(view.get_item_uid()).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        dmg_mult *= count.into_pvalue();
    }
    dmg.em *= dmg_mult;
    dmg.thermal *= dmg_mult;
    dmg.kinetic *= dmg_mult;
    dmg.explosive *= dmg_mult;
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

fn get_ftr_abil_kamikaze<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<DmgKinds<PValue>>>
where
    V: CalcItemView,
{
    let mut dmg = get_dmg_values(
        ctx,
        calc,
        view,
        ctx.ac().ftr_abil_kamikaze_dmg_em,
        ctx.ac().ftr_abil_kamikaze_dmg_therm,
        ctx.ac().ftr_abil_kamikaze_dmg_kin,
        ctx.ac().ftr_abil_kamikaze_dmg_expl,
    )?;
    if let Ok(u_fighter) = ctx.u_data.items.get(view.get_item_uid()).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        let dmg_mult = count.into_pvalue();
        dmg.em *= dmg_mult;
        dmg.thermal *= dmg_mult;
        dmg.kinetic *= dmg_mult;
        dmg.explosive *= dmg_mult;
    }
    Some(Output::Simple(OutputSimple {
        instance: dmg,
        delay: PValue::ZERO,
    }))
}

fn get_dmg_values_standard<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<DmgKinds<PValue>>
where
    V: CalcItemView,
{
    get_dmg_values(
        ctx,
        calc,
        view,
        ctx.ac().em_dmg,
        ctx.ac().therm_dmg,
        ctx.ac().kin_dmg,
        ctx.ac().expl_dmg,
    )
}
fn get_dmg_values<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    view: V,
    em_attr_rid: Option<RAttrId>,
    therm_attr_rid: Option<RAttrId>,
    kin_attr_rid: Option<RAttrId>,
    expl_attr_rid: Option<RAttrId>,
) -> Option<DmgKinds<PValue>>
where
    V: CalcItemView,
{
    Some(DmgKinds {
        // When item is not loaded, return None on attempt to fetch EM damage
        em: PValue::from_finite_value_clamped(view.get_oattr_afb_ol2(ctx, calc, em_attr_rid, Value::ZERO)?),
        thermal: PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, therm_attr_rid, Value::ZERO)),
        kinetic: PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, kin_attr_rid, Value::ZERO)),
        explosive: PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, expl_attr_rid, Value::ZERO)),
    })
}
