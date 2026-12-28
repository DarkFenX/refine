use super::{
    eci_autocharge::get_eci_autocharge,
    eci_charge_rate::get_eci_charge_rate,
    eci_crystal::{calc_crystal_cycle_count, get_eci_crystal},
    eci_uncharged::get_eci_uncharged,
    eci_undepletable::get_eci_undepletable,
    shared::EffectChargeInfo,
};
use crate::{
    Count, InfCount, PValue,
    nd::{NEffectChargeDepl, NEffectChargeDeplCrystal},
    rd::{REffect, REffectChargeLoc, RItemFlexData},
    svc::{SvcCtx, calc::Calc},
    ud::{UData, UItem, UItemId, UModule},
};

pub(in crate::svc::cycle) fn get_eci_module(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item: &UItem,
    module: &UModule,
    effect: &REffect,
) -> EffectChargeInfo {
    make_eci_module(
        ctx.u_data,
        item,
        module,
        effect,
        |charge_uid, charge_rifd, charge_hp| calc_crystal_cycle_count(ctx, calc, charge_uid, charge_rifd, charge_hp),
    )
}

/// Checks if a module effect can run for at least one cycle, without using calculated values.
pub(in crate::svc) fn has_module_effect_charges(
    u_data: &UData,
    item: &UItem,
    module: &UModule,
    effect: &REffect,
) -> bool {
    // It does not matter here for how long crystals last
    !make_eci_module(u_data, item, module, effect, |_, _, _| InfCount::Count(Count::ONE)).is_unrunnable()
}

fn make_eci_module(
    u_data: &UData,
    item: &UItem,
    module: &UModule,
    effect: &REffect,
    get_crystal_cycle_count: impl FnOnce(UItemId, &RItemFlexData, PValue) -> InfCount,
) -> EffectChargeInfo {
    match &effect.charge {
        Some(r_charge) => match r_charge.location {
            REffectChargeLoc::Autocharge => get_eci_autocharge(item, effect.rid),
            REffectChargeLoc::Loaded(n_charge_depletion) => match n_charge_depletion {
                NEffectChargeDepl::ChargeRate(n_charge_rate) => get_eci_charge_rate(n_charge_rate, u_data, module),
                NEffectChargeDepl::Crystal(n_charge_crystal) => {
                    get_eci_crystal(n_charge_crystal, u_data, module, get_crystal_cycle_count)
                }
                NEffectChargeDepl::Undepletable => get_eci_undepletable(),
            },
            // targetAttack effect has 2 distinct options for modules:
            // - lasers: regular crystal cycle getter
            // - civilian guns: infinite cycles
            // Here, we rely on module capacity to differentiate between those
            REffectChargeLoc::TargetAttack => {
                match module.get_r_item_base().unwrap().capacity > PValue::FLOAT_TOLERANCE {
                    true => {
                        let n_charge_crystal = NEffectChargeDeplCrystal { .. };
                        get_eci_crystal(n_charge_crystal, u_data, module, get_crystal_cycle_count)
                    }
                    false => get_eci_undepletable(),
                }
            }
        },
        None => get_eci_uncharged(),
    }
}
