use crate::{
    Count, InfCount, PValue, UnitInterval, Value,
    nd::NEffectChargeDeplCrystal,
    rd::{RAttrConsts, RItemFlexData},
    svc::{SvcCtx, calc::Calc, cycle::effect_charge_info::EffectChargeInfo},
    ud::UModule,
};

pub(in crate::svc::cycle) fn get_eci_crystal(
    ctx: &SvcCtx,
    calc: &mut Calc,
    module: &UModule,
    n_charge_crystal: NEffectChargeDeplCrystal,
) -> EffectChargeInfo {
    EffectChargeInfo {
        fully_charged: internal_cycle_count(ctx, calc, module),
        part_charged: None,
        can_run_uncharged: n_charge_crystal.can_run_uncharged,
    }
}

fn internal_cycle_count(ctx: &SvcCtx, calc: &mut Calc, module: &UModule) -> InfCount {
    let Some(charge_count) = module.get_charge_count(ctx.u_data) else {
        return InfCount::Count(Count::ZERO);
    };
    if charge_count == Count::ZERO {
        return InfCount::Count(Count::ZERO);
    }
    let charge_uid = module.get_charge_uid().unwrap();
    let charge_item = ctx.u_data.items.get(charge_uid);
    let charge_attrs = match charge_item.get_r_item_flex_data() {
        Some(rifd) if is_crystal_usable(ctx.ac(), rifd) => &rifd.attrs,
        // Charge is not loaded, or is not usable
        _ => return InfCount::Count(Count::ZERO),
    };
    if charge_attrs
        .get_opt(ctx.ac().crystals_get_damaged)
        .map(|v| !v.is_flag_set())
        .unwrap_or(true)
    {
        return InfCount::Infinite;
    }
    // Damage or chance of 0 or not defined - can cycle infinitely
    let dmg = match calc.get_item_oattr_ol2(ctx, charge_uid, ctx.ac().crystal_volatility_dmg) {
        Some(dmg) => match dmg < Value::FLOAT_TOLERANCE {
            true => return InfCount::Infinite,
            false => PValue::from_value_unchecked(dmg),
        },
        None => return InfCount::Infinite,
    };
    let chance = match calc.get_item_oattr_ol2(ctx, charge_uid, ctx.ac().crystal_volatility_chance) {
        Some(chance) => match chance < Value::FLOAT_TOLERANCE {
            true => return InfCount::Infinite,
            false => UnitInterval::from_value_clamped(chance),
        },
        None => return InfCount::Infinite,
    };
    let hp = match charge_attrs.get_opt(ctx.ac().hp) {
        Some(&hp) => PValue::from_finite_value_clamped(hp),
        None => PValue::ZERO,
    };
    let procs_until_killed = (hp / dmg).ceil_unerr();
    let cycle_count_per_charge = Count::from_pvalue_trunced(procs_until_killed / chance.into_pvalue());
    InfCount::Count(charge_count * cycle_count_per_charge)
}

fn is_crystal_usable(attr_consts: &RAttrConsts, charge_rifd: &RItemFlexData) -> bool {
    // Crystals without HP cannot be used, even those which do not get damaged
    charge_rifd
        .attrs
        .get_opt(attr_consts.hp)
        .is_some_and(|&hp| hp > Value::FLOAT_TOLERANCE)
}
