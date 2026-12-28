use crate::{
    Count, InfCount, PValue, UnitInterval, Value,
    nd::NEffectChargeDeplCrystal,
    rd::{RAttrConsts, RItemFlexData},
    svc::{SvcCtx, calc::Calc, cycle::effect_charge_info::shared::EffectChargeInfo},
    ud::{UData, UItemId, UModule},
};

pub(super) fn get_eci_crystal(
    u_data: &UData,
    module: &UModule,
    n_charge_crystal: NEffectChargeDeplCrystal,
    get_crystal_cycle_count: impl FnOnce(UItemId, &RItemFlexData, PValue) -> InfCount,
) -> EffectChargeInfo {
    EffectChargeInfo {
        fully_charged: internal_cycle_count(u_data, module, get_crystal_cycle_count),
        part_charged: None,
        can_run_uncharged: n_charge_crystal.can_run_uncharged,
    }
}

fn internal_cycle_count(
    u_data: &UData,
    module: &UModule,
    get_crystal_cycle_count: impl FnOnce(UItemId, &RItemFlexData, PValue) -> InfCount,
) -> InfCount {
    let charge_count = match module.get_charge_count(u_data) {
        Some(charge_count) if charge_count > Count::ZERO => charge_count,
        _ => return InfCount::Count(Count::ZERO),
    };
    let charge_uid = module.get_charge_uid().unwrap();
    let (charge_rifd, charge_hp) = match u_data.items.get(charge_uid).get_r_item_flex_data() {
        Some(rifd) if let Some(hp) = get_crystal_hp(u_data.get_rd().get_attr_consts(), rifd) => (rifd, hp),
        // Charge is not loaded, or is not usable
        _ => return InfCount::Count(Count::ZERO),
    };
    match get_crystal_cycle_count(charge_uid, charge_rifd, charge_hp) {
        // Crystals are damaged after a cycle, so any usable crystal lasts for at least one
        InfCount::Count(cycle_count) => InfCount::Count(charge_count * cycle_count.max(Count::ONE)),
        InfCount::Infinite => InfCount::Infinite,
    }
}

/// Calculate how many cycles one crystal lasts for.
pub(super) fn calc_crystal_cycle_count(
    ctx: &SvcCtx,
    calc: &mut Calc,
    charge_uid: UItemId,
    charge_rifd: &RItemFlexData,
    charge_hp: PValue,
) -> InfCount {
    if charge_rifd
        .attrs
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
    let procs_until_killed = (charge_hp / dmg).ceil_unerr();
    InfCount::Count(Count::from_pvalue_trunced(procs_until_killed / chance.into_pvalue()))
}

fn get_crystal_hp(attr_consts: &RAttrConsts, charge_rifd: &RItemFlexData) -> Option<PValue> {
    // Crystals without HP cannot be used, even those which do not get damaged
    match charge_rifd.attrs.get_opt(attr_consts.hp) {
        Some(&hp) if hp > Value::FLOAT_TOLERANCE => Some(PValue::from_value_unchecked(hp)),
        _ => None,
    }
}
