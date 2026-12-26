use crate::{
    PValue, Value,
    nd::NEffectOutputGetter,
    rd::{RAttrId, REffect},
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView},
        funcs,
        output::{Output, OutputSimple},
    },
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter - to avoid excessive monomorphization, all the getters which produce PValue are aggregated
// into single enum
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) enum NEffectGeneralOutputGetter {
    CapConsumer,
    RepShield,
    RepArmor,
    RepHull,
    PowerTransfer,
    // Neut-related
    Neut,
    NeutNosf,
    NeutAoe,
    NeutBomb,
    NeutDdWarmup,
    NeutFtrAbil,
    // Variants specific to a single effect
    PowerBooster,
}
impl NEffectOutputGetter for NEffectGeneralOutputGetter {
    type Instance = PValue;
    type XArgs = ();

    fn get<V>(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        effect: &REffect,
        _xargs: Self::XArgs,
    ) -> Option<Output<Self::Instance>>
    where
        V: CalcItemView,
    {
        match self {
            Self::CapConsumer => get_attr_l2(ctx, calc, view, effect, effect.discharge_attr_rid, true),
            Self::RepShield => get_attr_l2(ctx, calc, view, effect, ctx.ac().shield_bonus, true),
            // Use L1 getter because of AARs, they need pre-multiplication value to work with
            Self::RepArmor => get_attr_l1(ctx, calc, view, effect, ctx.ac().armor_dmg_amount, false),
            Self::RepHull => get_attr_l2(ctx, calc, view, effect, ctx.ac().struct_dmg_amount, false),
            Self::PowerTransfer => get_attr_l2(ctx, calc, view, effect, ctx.ac().power_transfer_amount, false),
            // Neut-related
            Self::Neut => get_attr_l2(ctx, calc, view, effect, ctx.ac().energy_neut_amount, true),
            Self::NeutNosf => get_neut_nosf(ctx, calc, view, effect),
            Self::NeutAoe => get_neut_aoe(ctx, calc, view),
            Self::NeutBomb => get_neut_bomb(ctx, calc, view),
            Self::NeutDdWarmup => get_attr_l2(ctx, calc, view, effect, ctx.ac().doomsday_energy_neut_amount, true),
            Self::NeutFtrAbil => get_neut_ftr_abil(ctx, calc, view),
            // Variants specific to a single effect
            Self::PowerBooster => get_power_booster(ctx, calc, view),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter-related private functions
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_attr_l1<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    view: V,
    effect: &REffect,
    attr_rid: Option<RAttrId>,
    applied_at_start: bool,
) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    Some(Output::Simple(OutputSimple {
        instance: PValue::from_finite_value_clamped(view.get_oattr_ffb_l1(ctx, calc, attr_rid, Value::ZERO)),
        delay: match applied_at_start {
            true => PValue::ZERO,
            false => funcs::get_effect_duration_s(ctx, calc, view, effect)?,
        },
    }))
}

fn get_attr_l2<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    view: V,
    effect: &REffect,
    attr_rid: Option<RAttrId>,
    applied_at_start: bool,
) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    Some(Output::Simple(OutputSimple {
        instance: PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, attr_rid, Value::ZERO)),
        delay: match applied_at_start {
            true => PValue::ZERO,
            false => funcs::get_effect_duration_s(ctx, calc, view, effect)?,
        },
    }))
}

fn get_neut_nosf<V>(ctx: &SvcCtx, calc: &mut Calc, view: V, effect: &REffect) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    // Not a blood raider ship - not considered as a neut
    if !view.get_oattr_ol2(ctx, calc, ctx.ac().nos_override)?.is_flag_set() {
        return None;
    }
    get_attr_l2(ctx, calc, view, effect, ctx.ac().power_transfer_amount, false)
}

fn get_neut_aoe<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    let instance =
        PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(ctx, calc, ctx.ac().energy_neut_amount, Value::ZERO));
    let delay = PValue::from_finite_value_clamped(
        view.get_oattr_ffb_l2(ctx, calc, ctx.ac().doomsday_warning_duration, Value::ZERO) / Value::THOUSAND,
    );
    Some(Output::Simple(OutputSimple { instance, delay }))
}

fn get_neut_bomb<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    let instance = view.get_oattr_ffb_l2(ctx, calc, ctx.ac().energy_neut_amount, Value::ZERO);
    let mut instance = match instance > Value::ZERO {
        true => PValue::from_value_unchecked(instance),
        // Do not return neut output for non-neut bombs
        false => return None,
    };
    if let Some(mult) = ctx.u_data.get_charge_mult(view.get_item_uid()) {
        instance *= mult;
    }
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}

fn get_neut_ftr_abil<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    let mut instance = PValue::from_finite_value_clamped(view.get_oattr_ffb_l2(
        ctx,
        calc,
        ctx.ac().ftr_abil_energy_neut_amount,
        Value::ZERO,
    ));
    if let Ok(u_fighter) = ctx.u_data.items.get(view.get_item_uid()).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        instance *= count.into_pvalue();
    }
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}

fn get_power_booster<V>(ctx: &SvcCtx, calc: &mut Calc, view: V) -> Option<Output<PValue>>
where
    V: CalcItemView,
{
    let charge_uid = view.get_charge_uid(ctx)?;
    let attr_consts = ctx.ac();
    let instance = PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(
        ctx,
        charge_uid,
        attr_consts.capacitor_bonus,
        Value::ZERO,
    ));
    Some(Output::Simple(OutputSimple {
        instance,
        delay: PValue::ZERO,
    }))
}
