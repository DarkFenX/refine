"""
Breacher handling of RSH is assumed to be the same as with RAH: breacher damage is counted as EM
damage. Here, we test interactions between breacher pods and RSH.
"""

from fw import approx
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_damage_kind(client, consts):
    # Check that breacher pods are considered as EM damage
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        shield_resos=(1, 0.8, 0.6, 0.5),
        hps=(1, 1, 1))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(0, 0, 0, 0, (1, 0.01)))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_fit.change(reactive_incoming_dps=(1, 0, 0, 0, (1, 0.01)))
    # Verification - mixing up with EM damage shouldn't change results
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)


def test_hp_changed(client, consts):
    # Since amount of HP dictates how much ship takes from a breacher, make sure RSH adapts to
    # changes to it
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        shield_resos=(1, 0.8, 0.6, 0.5),
        hps=(1600, 1600, 1600))
    eve_boost_attr_id = client.mk_eve_attr()
    eve_shield_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=consts.EveAttr.shield_capacity)
    eve_shield_effect_id = client.mk_eve_effect(mod_info=[eve_shield_mod])
    eve_shield_rig_id = client.mk_eve_item(attrs={eve_boost_attr_id: 700}, eff_ids=[eve_shield_effect_id])
    eve_armor_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=consts.EveAttr.armor_hp)
    eve_armor_effect_id = client.mk_eve_effect(mod_info=[eve_armor_mod])
    eve_armor_rig_id = client.mk_eve_item(attrs={eve_boost_attr_id: 700}, eff_ids=[eve_armor_effect_id])
    eve_hull_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=consts.EveAttr.hp)
    eve_hull_effect_id = client.mk_eve_effect(mod_info=[eve_hull_mod])
    eve_hull_rig_id = client.mk_eve_item(attrs={eve_boost_attr_id: 700}, eff_ids=[eve_hull_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(0, 65, 100, 144, (160, 0.01)))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification - breacher DPS is 48
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.685)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3425)
    # Action
    api_shield_rig = api_fit.add_rig(type_id=eve_shield_rig_id)
    # Verification - breacher DPS is 160
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.8425)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(12800)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.42125)
    # Action
    api_shield_rig.remove()
    # Verification - breacher DPS is 48
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.685)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3425)
    # Action
    api_armor_rig = api_fit.add_rig(type_id=eve_armor_rig_id)
    # Verification - breacher DPS is 160
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.8425)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(12800)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.42125)
    # Action
    api_armor_rig.remove()
    # Verification - breacher DPS is 48
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.685)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3425)
    # Action
    api_fit.add_rig(type_id=eve_hull_rig_id)
    # Verification - breacher DPS is 160
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.8425)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.armor_hp_attr_id].modified == approx(1600)
    assert api_ship.attrs[eve_basic_info.hull_hp_attr_id].modified == approx(12800)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.42125)


def test_resist_changed(client, consts):
    # Since amount of HP dictates how much ship takes from a breacher, make sure RSH adapts to
    # changes to it
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        shield_resos=(1, 0.8, 0.6, 0.5),
        hps=(3200, 3200, 3200))
    eve_boost_attr_id = client.mk_eve_attr()
    eve_resist_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=eve_basic_info.res_breach_attr_id)
    eve_resist_effect_id = client.mk_eve_effect(mod_info=[eve_resist_mod])
    eve_weak_bdc_id = client.mk_eve_item(attrs={eve_boost_attr_id: -40}, eff_ids=[eve_resist_effect_id])
    eve_strong_bdc_id = client.mk_eve_item(attrs={eve_boost_attr_id: -80}, eff_ids=[eve_resist_effect_id])
    eve_absolute_bdc_id = client.mk_eve_item(attrs={eve_boost_attr_id: -100}, eff_ids=[eve_resist_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(0, 65, 100, 144, (160, 0.01)))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification - breacher DPS is 96
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1.0)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.8425)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.res_breach_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5575)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.42125)
    # Action
    api_module = api_fit.add_module(type_id=eve_weak_bdc_id)
    # Verification - breacher DPS is 57.6
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.6025)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.97)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.8275)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.res_breach_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.6025)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.582)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.41375)
    # Action
    api_module.change_module(type_id=eve_strong_bdc_id)
    # Verification - breacher DPS is 19.2
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.655)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.res_breach_attr_id].modified == approx(0.2)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3275)
    # Action
    api_module.change_module(type_id=eve_absolute_bdc_id)
    # Verification - breacher DPS is 0
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.655)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.res_breach_attr_id].modified == approx(0)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3275)
    # Action
    api_fit.change(reactive_incoming_dps=(0, 0, 0, 0, (160, 0.01)))
    # Verification - breacher DPS is 0, other dps is 0 too, no adaptation
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.res_breach_attr_id].modified == approx(0)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.68)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.51)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.425)
