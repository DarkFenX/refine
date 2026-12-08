from fw import approx
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_complete_single(client, consts):
    # Check simulation of single RSH, with sim state loop detected before sim tick limit is broken.
    # Also check non-dogma attribute values.
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(40, 65, 100, 144))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].base == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].base == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.925)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].base == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.82)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].base == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.655)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.74)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.492)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.3275)


def test_complete_double_synced(client, consts):
    # Check simulation of dual RSHs, with sim state loop detected before sim tick limit is broken.
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(1, 0.8, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(40, 65, 100, 144))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh1 = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    api_rsh2 = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh1.update()
    assert api_rsh1.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_rsh1.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.88)
    assert api_rsh1.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.805)
    assert api_rsh1.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.745)
    api_rsh2.update()
    assert api_rsh2.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.97)
    assert api_rsh2.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.88)
    assert api_rsh2.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.805)
    assert api_rsh2.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.745)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.9447086)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.6305767)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.4011419)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.2899445)
