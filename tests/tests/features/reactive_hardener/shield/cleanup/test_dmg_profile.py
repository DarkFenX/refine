from fw import approx
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_reactive_to_reactive(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    eve_implant_attr_id = client.mk_eve_attr()
    eve_implant_mods = [
        client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=consts.EveModLoc.ship,
            op=consts.EveModOp.post_percent,
            affector_attr_id=eve_implant_attr_id,
            affectee_attr_id=attr_id)
        for attr_id in (
            eve_basic_info.shield_res_em_attr_id,
            eve_basic_info.shield_res_therm_attr_id,
            eve_basic_info.shield_res_kin_attr_id,
            eve_basic_info.shield_res_expl_attr_id)]
    eve_implant_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=eve_implant_mods)
    eve_implant_id = client.mk_eve_item(attrs={eve_implant_attr_id: -10}, eff_ids=[eve_implant_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 0, 0))
    api_fit.add_implant(type_id=eve_implant_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.53)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.424)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_fit.change(reactive_incoming_dps=(0, 0, 1, 1))
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.53)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.318)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.265)


def test_default_to_default(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol(default_incoming_dps=(1, 1, 0, 0))
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.7)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.7)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.7)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.56)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_sol.change(default_incoming_dps=(0, 0, 1, 1))
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.7)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.7)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.42)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.35)
