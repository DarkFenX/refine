from fw.api import ValOptions
from tests.opt_dmg import make_eve_dmg_mod, make_eve_ship, setup_opt_dmg_basics


def test_projectee_not_found(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_ship_id)
    api_tgt_ship.remove()
    # Verification
    api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        budget=10,
        stat_projectee_item_id=api_tgt_ship.id,
        status_code=400,
        json_predicate={'code': 'OPT-001', 'message': f'item {api_tgt_ship.id} not found'})


def test_projectee_cant_take_projs(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    eve_implant_id = client.mk_eve_implant()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_implant = api_tgt_fit.add_implant(type_id=eve_implant_id)
    # Verification
    api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        budget=10,
        stat_projectee_item_id=api_tgt_implant.id,
        status_code=400,
        json_predicate={'code': 'OPT-002', 'message': f"implant {api_tgt_implant.id} can't receive projections"})


def test_too_many_combinations(client, consts):
    # 30 candidates for 1000 slots give more combinations than a 64-bit index can count
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_ids = [
        make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1 + (i + 1) / 100)
        for i in range(30)]
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1000)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Verification
    api_fit.opt_fit_dmg(
        candidates_unlimited=dict.fromkeys(eve_mod_ids, 1),
        budget=10,
        status_code=422,
        json_predicate={'code': 'OPT-003', 'message': 'too many combinations of candidates for the free slots'})


def test_fit_fails_validation(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_other_id = client.mk_eve_module(attrs={eve_basic_info.cpu_attr_id: 20})
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1, cpu_output=10)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_fit.add_module(type_id=eve_other_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        budget=10,
        val_options=ValOptions(cpu=True),
        status_code=422,
        json_predicate={'code': 'OPT-004', 'message': 'fit fails validation with the free slots empty'})
    # Verification - without the failing validation, the request succeeds
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10)
    assert api_result.type_ids == [eve_mod_id]
