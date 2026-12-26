"""
In EVE, charges which reduce cap use do it via an effect, which is there only while there are any
charges left. Ancillary shield boosters can keep running after that. Here, we test that module
attributes, stats and validations agree on cap use of a module with a loaded charge, and that the
charge does not matter when it ran out, even when the module, the charge or its effect are unusual.
"""

from fw import approx
from fw.api import FitStatsOptions, StatsOptionCapDelta, StatTime, ValOptions


def test_charge_effect_mode(client, consts):
    eve_max_cap_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cap_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_shield_boosting,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 1000, eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_cap_bonus_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_volume_attr_id: 10, eve_cap_bonus_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_cap_attr_id: 750})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    stat_options = FitStatsOptions(cap_delta=[StatsOptionCapDelta(time=StatTime.burst())])
    val_options = ValOptions(unusable_cap=True)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(0)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(0)
    assert api_fit.validate(options=val_options).passed is True
    # Action
    api_module.charge.change_charge(effect_modes={eve_charge_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(1000)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(-200)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is False
    assert api_val.details.unusable_cap == (approx(750), {api_module.id: approx(1000)})
    # Action
    api_module.charge.change_charge(effect_modes={eve_charge_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(0)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(0)
    assert api_fit.validate(options=val_options).passed is True


def test_charge_no_effect(client, consts):
    # Charge belongs to the group of cap charges and has the bonus, but no effect which applies it
    eve_max_cap_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cap_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_shield_boosting,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 1000, eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_volume_attr_id: 10, eve_cap_bonus_attr_id: -100})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_cap_attr_id: 750})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    stat_options = FitStatsOptions(cap_delta=[StatsOptionCapDelta(time=StatTime.burst())])
    val_options = ValOptions(unusable_cap=True)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(1000)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(-200)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is False
    assert api_val.details.unusable_cap == (approx(750), {api_module.id: approx(1000)})


def test_module_not_booster(client, consts):
    # The effect of a cap charge is not limited to boosters
    eve_max_cap_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cap_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 1000, eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_cap_bonus_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_volume_attr_id: 10, eve_cap_bonus_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_cap_attr_id: 750})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    stat_options = FitStatsOptions(cap_delta=[StatsOptionCapDelta(time=StatTime.burst())])
    val_options = ValOptions(unusable_cap=True)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(0)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(0)
    assert api_fit.validate(options=val_options).passed is True


def test_module_other_attr(client, consts):
    # Booster uses attribute which is not affected by cap charges
    eve_max_cap_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_other_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cap_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_shield_boosting,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 1000, eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_module2_id = client.mk_eve_item(
        attrs={
            eve_use_attr_id: 1000, eve_other_use_attr_id: 500,
            eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_cap_bonus_attr_id,
        affectee_attr_id=eve_other_use_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_volume_attr_id: 10, eve_cap_bonus_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_cap_attr_id: 750})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module1_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    stat_options = FitStatsOptions(cap_delta=[StatsOptionCapDelta(time=StatTime.burst())])
    val_options = ValOptions(unusable_cap=True)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(1000)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(-200)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is False
    assert api_val.details.unusable_cap == (approx(750), {api_module.id: approx(1000)})
    # Action
    api_module.change_module(type_id=eve_module2_id)
    # Verification - charge removes use of the attribute it affects, but the booster doesn't need it
    assert api_module.update().attrs[eve_other_use_attr_id].modified == approx(0)
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(1000)
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert api_fit_stats.cap_delta.one() == approx(-200)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is False
    assert api_val.details.unusable_cap == (approx(750), {api_module.id: approx(1000)})


def test_charge_other_attr(client, consts):
    # Both booster and charge use non-standard attribute
    eve_max_cap_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cap_bonus_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_shield_boosting,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 1000, eve_cycle_time_attr_id: 5000, eve_capacity_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_cap_bonus_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    # Not a cap charge, and removes only a part of cap use
    eve_charge_id = client.mk_eve_item(
        attrs={eve_volume_attr_id: 10, eve_cap_bonus_attr_id: -40},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_cap_attr_id: 750})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    # Verification - 10 cycles with charges, the rest without them
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(600)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_delta=[
        StatsOptionCapDelta(time=StatTime.burst()),
        StatsOptionCapDelta(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled))]))
    assert api_fit_stats.cap_delta == [approx(-120), approx(-200)]
    assert api_fit.validate(options=ValOptions(unusable_cap=True)).passed is True
