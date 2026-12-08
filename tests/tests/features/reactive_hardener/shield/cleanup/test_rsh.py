from fw import approx
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_add_remove(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6,
        cycle_time=10000)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.7, 0.7, 0.7, 0.7),
        shift_amount=5,
        cycle_time=15000)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification - results for existing RSH should be reset too
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.81)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.825)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.815)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.95)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.725)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.725)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3606626)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.3605712)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.3650576)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3467472)
    # Action
    api_rsh1.remove()
    # Verification - results for remaining RSH should be reset too
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.625)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.825)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.42525)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.405)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4125)


def test_state_on_off(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.85000000001, 0.85000000001, 0.85000000001, 0.85000000001),
        shift_amount=6,
        cycle_time=10000)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.70000000001, 0.70000000001, 0.70000000001, 0.70000000001),
        shift_amount=5,
        cycle_time=15000)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.online)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.70000000001, accuracy=11)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_rsh2.change_module(state=consts.ApiModuleState.active)
    # Verification - results for existing RSH should be reset too
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.81)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.825)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.815)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.95)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.725)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.725)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3606626)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.3605712)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.3650576)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3467472)
    # Action
    api_rsh1.change_module(state=consts.ApiModuleState.online)
    # Verification - results for remaining RSH should be reset too
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85000000001, accuracy=11)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.625)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.825)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.42525)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.405)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4125)


def test_effect_mode_on_off(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.85000000001, 0.85000000001, 0.85000000001, 0.85000000001),
        shift_amount=6,
        cycle_time=10000)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.70000000001, 0.70000000001, 0.70000000001, 0.70000000001),
        shift_amount=5,
        cycle_time=15000)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.online)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.70000000001, accuracy=11)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.70000000001, accuracy=11)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_rsh2.change_module(effect_modes={eve_basic_info.rsh_effect_id: consts.ApiEffMode.force_run})
    # Verification - results for existing RSH should be reset too
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.81)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.825)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.815)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.95)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.725)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.725)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3606626)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.3605712)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.3650576)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3467472)
    # Action
    api_rsh1.change_module(effect_modes={eve_basic_info.rsh_effect_id: consts.ApiEffMode.force_stop})
    # Verification - results for remaining RSH should be reset too
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85000000001, accuracy=11)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.625)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.675)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.825)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.42525)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.405)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4125)


def test_attr_changed_res_em(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp1_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp2_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_em_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.685)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.76)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.94)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.76)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4155387)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.3789277)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4150307)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig.remove()
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)


def test_attr_changed_res_therm(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp1_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp2_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_therm_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.76)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.685)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.76)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.94)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3849424)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4090459)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4150307)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig.remove()
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)


def test_attr_changed_res_kin(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp1_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp2_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_kin_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.76)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.685)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.76)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.94)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3849424)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.3895675)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig.remove()
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)


def test_attr_changed_res_expl(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp1_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp2_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_expl_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.76)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.76)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.805)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.3976246)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.3976537)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4214448)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3920054)
    # Action
    api_rig.remove()
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)


def test_attr_changed_shift_amount(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_rsh1_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp1_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_rsh2_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        grp_id=eve_grp2_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_shift_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_shift_boost_attr_id,
        affectee_attr_id=eve_basic_info.res_shift_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_shift_boost_attr_id: -50}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh1_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh2_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.835)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.925)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.775)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4495412)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4055022)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4291542)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.450441)


def test_attr_changed_cycle_time(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_d1_cycle_time_attr_id = client.alloc_attr_id(datas=[eve_d1, eve_d2])
    eve_d2_cycle_time_attr_id = client.alloc_attr_id(datas=[eve_d1, eve_d2])
    eve_d1_basic_info = setup_reactive_basics(
        client=client,
        consts=consts,
        datas=[eve_d1],
        attr_cycle_time=eve_d1_cycle_time_attr_id)
    eve_d2_basic_info = setup_reactive_basics(
        client=client,
        consts=consts,
        datas=[eve_d2],
        attr_cycle_time=eve_d2_cycle_time_attr_id)
    eve_rsh_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    make_eve_rsh(
        client=client,
        datas=[eve_d1],
        basic_info=eve_d1_basic_info,
        id_=eve_rsh_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    make_eve_rsh(
        client=client,
        datas=[eve_d2],
        basic_info=eve_d2_basic_info,
        id_=eve_rsh_id,
        resos=(0.85, 0.85, 0.85, 0.85),
        shift_amount=6)
    eve_ship_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    make_eve_ship(
        client=client,
        datas=[eve_d1],
        basic_info=eve_d1_basic_info,
        id_=eve_ship_id,
        shield_resos=(0.64, 0.63, 0.6, 0.5))
    make_eve_ship(
        client=client,
        datas=[eve_d2],
        basic_info=eve_d2_basic_info,
        id_=eve_ship_id,
        shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.82)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.88)
    api_ship.update()
    assert api_ship.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.4426995)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.4357823)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.4729326)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.3941105)
    # Action
    api_rsh2.change_module(state=consts.ApiModuleState.overload)
    # Verification - results for both RSHs should be reset, despite only one having its attr updated
    api_rsh1.update()
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.8808824)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.85)
    assert api_rsh1.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.8641176)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.763)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.838)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.826)
    assert api_rsh2.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.973)
    api_ship.update()
    assert api_ship.attrs[eve_d1_basic_info.shield_res_em_attr_id].modified == approx(0.4377654)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_therm_attr_id].modified == approx(0.4357446)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_kin_attr_id].modified == approx(0.4309896)
    assert api_ship.attrs[eve_d1_basic_info.shield_res_expl_attr_id].modified == approx(0.42192)
    # Action - unlike for other attribute change tests, here we do source switch. Since duration
    # attribute is not hardcoded into simulator, it can change between sources. Sim stores attribute
    # ID for optimization reasons, and has to update it during source switch.
    api_sol.change_src(data=eve_d2)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.7573529)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.7273529)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.94)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.9752941)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.667)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.859)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.895)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.979)
    api_ship.update()
    assert api_ship.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.5263368)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.510575)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.508997)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.4787468)
    # Action
    api_rsh1.change_module(state=consts.ApiModuleState.overload)
    # Verification - on second source it should work as well, if attribute reference was updated
    # during source switch
    api_rsh1.update()
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.715)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.79)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.925)
    assert api_rsh1.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.715)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.79)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.925)
    assert api_rsh2.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_d2_basic_info.shield_res_em_attr_id].modified == approx(0.5378951)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_therm_attr_id].modified == approx(0.5166504)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_kin_attr_id].modified == approx(0.5188229)
    assert api_ship.attrs[eve_d2_basic_info.shield_res_expl_attr_id].modified == approx(0.4723543)
