from fw import approx, check_no_field
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_res_changed_em(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_em_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.715)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.76)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.925)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.448)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.45045)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.456)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4625)


def test_res_changed_therm(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_therm_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.715)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.76)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.925)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4576)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.441)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.456)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4625)


def test_res_changed_kin(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_kin_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.745)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.73)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.925)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.4768)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.4599)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.42)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4625)


def test_res_changed_expl(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_expl_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.775)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.48825)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.35)


def test_switch(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship1_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_ship2_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship2_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.632)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)


def test_not_loaded(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.85000000001, 0.85000000001, 0.85000000001, 0.85000000001),
        shift_amount=6)
    eve_ship1_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_ship2_id = client.alloc_item_id()
    eve_ship3_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship2_id)
    # Verification - not loaded ship should reset attributes and prevent sim from running
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85000000001, accuracy=11)
    api_ship.update()
    with check_no_field():
        api_ship.attrs  # ruff:ignore[useless-expression]
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship3_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.632)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)


def test_no_ship(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(
        client=client,
        basic_info=eve_basic_info,
        resos=(0.85000000001, 0.85000000001, 0.85000000001, 0.85000000001),
        shift_amount=6)
    eve_ship1_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_ship2_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.unset_ship()
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85000000001, accuracy=11)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85000000001, accuracy=11)
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship2_id)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.61)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.632)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
