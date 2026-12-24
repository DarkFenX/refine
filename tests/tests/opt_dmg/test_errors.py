from tests.opt_dmg import make_eve_dmg_mod, make_eve_ship, setup_opt_dmg_basics


def test_too_many_combinations(client, consts):
    # With that many slots the search does not work, and there are too many combinations to try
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
        json_predicate={'code': 'OPT-001', 'message': 'too many combinations of candidates to try'})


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
        status_code=422,
        json_predicate={'code': 'OPT-002', 'message': 'fit fails validation with any combination of candidates'})


def test_too_many_types(client, consts):
    # Every module does its own thing, so all of them have to be fitted together, and there are not
    # enough positions for that
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_ids = []
    for _ in range(501):
        eve_bonus_attr_id = client.mk_eve_attr()
        eve_mod = client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=consts.EveModLoc.ship,
            op=consts.EveModOp.post_mul,
            affector_attr_id=eve_bonus_attr_id,
            affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
        eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
        eve_mod_ids.append(client.mk_eve_module(
            attrs={eve_bonus_attr_id: 1.2}, eff_ids=[eve_effect_id], rack=consts.Rack.low))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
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
        json_predicate={'code': 'OPT-003', 'message': 'too many types of candidates which do different things'})
