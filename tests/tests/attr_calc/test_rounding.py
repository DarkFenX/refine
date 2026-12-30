from fw import Default, approx
from fw.api import FitStatsOptions, StatsOptionRounding


def get_values_simple(*, client, attr_id, base_values):
    eve_attr_id = client.mk_eve_attr(id_=attr_id)
    eve_item_ids = [client.mk_eve_item(attrs={eve_attr_id: base_value}) for base_value in base_values]
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_items = [api_fit.add_implant(type_id=eve_item_id) for eve_item_id in eve_item_ids]
    return [api_item.update().attrs[eve_attr_id].modified for api_item in api_items]


def get_value_simple(*, client, attr_id, base_value):
    return get_values_simple(client=client, attr_id=attr_id, base_values=[base_value])[0]


def test_cpu_down(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu, base_value=2.3333) == 2.33


def test_cpu_up(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu, base_value=2.6666) == 2.67


def test_cpu_modified(client, consts):
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20.005, eve_affectee_attr_id: 1.9444},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_implant(type_id=eve_item_id)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == 2.33
    api_mod = api_item.mods[eve_affectee_attr_id].find_by_affector_item(affector_item_id=api_item.id).one()
    assert api_mod.applied_str == approx(20.005)


def test_cpu_output(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu_output, base_value=2.6666) == 2.67


def test_power(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.power, base_value=2.6666) == 2.67


def test_power_output(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.power_output, base_value=2.6666) == 2.67


def test_other(client):
    assert get_value_simple(client=client, attr_id=Default, base_value=2.6666) == approx(2.6666)


def test_cpu_half(client, consts):
    # Exact value of a float number decides. 2.345 is slightly above the half, 2.675 is slightly
    # below it, 2.375 is right on it, and those go away from zero
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.cpu,
        base_values=[2.345, 2.675, 2.375, 0, -2.345, -2.675, -2.375]) == [2.35, 2.67, 2.38, 0, -2.35, -2.67, -2.38]


def test_cpu_output_half(client, consts):
    # Exact value of a float number decides. 2.345 is slightly above the half, 2.675 is slightly
    # below it, 2.375 is right on it, and those go away from zero
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.cpu_output,
        base_values=[2.345, 2.675, 2.375, 0, -2.345, -2.675, -2.375]) == [2.35, 2.67, 2.38, 0, -2.35, -2.67, -2.38]


def test_power_half(client, consts):
    # Exact value of a float number decides. 2.345 is slightly above the half, 2.675 is slightly
    # below it, 2.375 is right on it, and those go away from zero
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.power,
        base_values=[2.345, 2.675, 2.375, 0, -2.345, -2.675, -2.375]) == [2.35, 2.67, 2.38, 0, -2.35, -2.67, -2.38]


def test_power_output_half(client, consts):
    # Exact value of a float number decides. 2.345 is slightly above the half, 2.675 is slightly
    # below it, 2.375 is right on it, and those go away from zero
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.power_output,
        base_values=[2.345, 2.675, 2.375, 0, -2.345, -2.675, -2.375]) == [2.35, 2.67, 2.38, 0, -2.35, -2.67, -2.38]


def test_half_use(client, consts):
    # Tested on Tranquility on 2026-12-30 in space: Vexor (300 CPU) with the CPU skill 5, 4x 'Lance'
    # Medium EMP Smartbomb (37.5 CPU), 4x Remote Sensor Dampener I (35 CPU) and 4x Drone Damage
    # Amplifier I (27 CPU) has 14.48 CPU left. With the WU skill 5, a smartbomb takes 28.125 CPU,
    # which is rounded up on its own. If just the sum was rounded, 14.5 CPU would be left
    eve_affector_attr_id = client.mk_eve_attr()
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    eve_srq_id = client.mk_eve_item()
    eve_use_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_output_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_output_attr_id)
    eve_use_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod])
    eve_output_effect_id = client.mk_eve_effect(mod_info=[eve_output_mod])
    eve_skill1_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_output_effect_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_affector_attr_id: -25}, eff_ids=[eve_use_effect_id])
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 37.5}, srqs={eve_srq_id: 1})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 35})
    eve_module3_id = client.mk_eve_item(attrs={eve_use_attr_id: 27})
    eve_ship_id = client.mk_eve_ship(attrs={eve_output_attr_id: 300})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_fit.add_skill(type_id=eve_skill2_id, level=5)
    api_fit.set_ship(type_id=eve_ship_id)
    for eve_module_id in (eve_module1_id, eve_module2_id, eve_module3_id):
        for _ in range(4):
            api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cpu=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]))
    assert api_fit_stats.cpu == [(360.52, 375), (360.52, 375)]


def test_half_skill(client, consts):
    # Attributes of skills are calculated separately from all the other items
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_skill_id = client.mk_eve_skill(attrs={eve_use_attr_id: 2.345, eve_output_attr_id: 2.345})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_skill.update()
    assert api_skill.attrs[eve_use_attr_id].modified == 2.35
    assert api_skill.attrs[eve_output_attr_id].modified == 2.35


def test_half_permutations(client, consts):
    # Tested on Tranquility on 2026-12-30 in space: Thorax (860 powergrid) with the PG skill 5, T1
    # RCU and T2 RCU has 1359.87 or 1359.88, it can change after undocking again. When docked, it
    # does not depend on the order modules were fitted in (tested on 2026-12-28). Order of modifiers
    # with the same operator is random in EVE, and here it decides which way the half goes
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_module_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_module_effect_id = client.mk_eve_effect(mod_info=[eve_module_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_skill_effect_id])
    eve_module1_id = client.mk_eve_item(attrs={eve_affector_attr_id: 1.1}, eff_ids=[eve_module_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_affector_attr_id: 1.15}, eff_ids=[eve_module_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 860})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id)
    api_module2 = api_fit.add_module(type_id=eve_module2_id)
    api_stats_options = FitStatsOptions(powergrid=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)])
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == 1359.88
    assert api_fit.get_stats(options=api_stats_options).powergrid == [(0, 1359.88), (0, 1359.87)]
    # Action
    api_module1.remove()
    # Verification - there is just one order with one module, 860 * 1.15 * 1.25 = 1236.25
    assert api_fit.get_stats(options=api_stats_options).powergrid == [(0, 1236.25), (0, 1236.25)]
    # Action
    api_module2.change_module(type_id=eve_module1_id)
    api_fit.add_module(type_id=eve_module2_id)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == 1359.88
    assert api_fit.get_stats(options=api_stats_options).powergrid == [(0, 1359.88), (0, 1359.87)]


def test_half_brain(client, consts):
    # Tested on Tranquility on 2026-12-29: Skybreaker (44 powergrid) with the PG skill 5, EG-601
    # (1%) and t1 ancillary current router (10%) has 61.10 powergrid. Exact value is 61.105, and it
    # goes down regardless of order the rig and the combined skill with implant are applied in
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id])
    eve_implant_id = client.mk_eve_implant(attrs={eve_affector_attr_id: 1}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 10}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 44})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_implant(type_id=eve_implant_id)
    api_fit.add_rig(type_id=eve_rig_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == 61.1
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]))
    assert api_fit_stats.powergrid == [(0, 61.1), (0, 61.1)]


def test_half_implants(client, consts):
    # Tested on Tranquility on 2026-12-29: Bantam (200 CPU) with the CPU skill 5 and Genolution CA-2
    # (2.1% when it is alone) has 260.35 CPU with EE-602 (2%), and 270.57 CPU with EE-606 (6%).
    # Skill always goes before implants, and that is enough for the former. Order of implants
    # depends on everything what is plugged in, so for the latter 270.56 is possible as well
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id])
    eve_implant1_id = client.mk_eve_implant(attrs={eve_affector_attr_id: 2.1}, eff_ids=[eve_effect_id])
    eve_implant2_id = client.mk_eve_implant(attrs={eve_affector_attr_id: 2}, eff_ids=[eve_effect_id])
    eve_implant3_id = client.mk_eve_implant(attrs={eve_affector_attr_id: 6}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 200})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_implant(type_id=eve_implant1_id)
    api_implant = api_fit.add_implant(type_id=eve_implant2_id)
    api_fit.set_ship(type_id=eve_ship_id)
    api_stats_options = FitStatsOptions(cpu=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)])
    # Verification
    assert api_fit.get_stats(options=api_stats_options).cpu == [(0, 260.35), (0, 260.35)]
    # Action
    api_implant.remove()
    api_fit.add_implant(type_id=eve_implant3_id)
    # Verification
    assert api_fit.get_stats(options=api_stats_options).cpu == [(0, 270.57), (0, 270.56)]


def test_half_penalized(client, consts):
    # CPU and powergrid are not penalized in EVE. Order of penalized modifications is defined by
    # their strength, so there is just one possible value, 41 * 0.9 * 1.15 = 42.435
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output, stackable=False)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_module1_id = client.mk_eve_item(attrs={eve_affector_attr_id: 1.15}, eff_ids=[eve_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_affector_attr_id: 0.9}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 41})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module1_id)
    api_fit.add_module(type_id=eve_module2_id)
    api_stats_options = FitStatsOptions(powergrid=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)])
    # Verification
    assert api_fit.get_stats(options=api_stats_options).powergrid == [(0, 42.43), (0, 42.43)]


def test_half_limit(client, consts):
    # CPU and powergrid do not have limits in EVE. Limited value is rounded the same way as a
    # regular one, and 10.815 is slightly less than a half when it is stored as a float
    eve_limit_attr_id = client.mk_eve_attr()
    eve_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output, max_attr_id=eve_limit_attr_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_attr_id: 20, eve_limit_attr_id: 10.815})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_stats_options = FitStatsOptions(powergrid=[
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)])
    # Verification
    assert api_fit.get_stats(options=api_stats_options).powergrid == [(0, 10.81), (0, 10.81)]
