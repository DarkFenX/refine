from fw.api import ValOptions


def test_indirect(client, consts):
    # Tried implant brings duration of a module which is already there to 0
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_mod_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_cycle_time_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_module_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_implant1_id = client.mk_eve_implant(attrs={eve_mod_attr_id: -99}, eff_ids=[eve_mod_effect_id])
    eve_implant2_id = client.mk_eve_implant(attrs={eve_mod_attr_id: -100}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_duration=True),
        passing=[eve_implant1_id],
        failing=[eve_implant2_id])


def test_state(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_drone_id = client.mk_eve_drone(eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification
    assert api_fit.try_fit_items(
        type_ids=[eve_module_id, eve_drone_id],
        val_options=ValOptions(effect_duration=True)) == {eve_module_id: 1, eve_drone_id: 1}
    assert api_fit.try_fit_items(
        type_ids=[eve_module_id, eve_drone_id],
        val_options=ValOptions(effect_duration=True),
        state_add_module_max=consts.ApiModuleState.active,
        state_add_drone=consts.ApiMinionState.engaging) == {}


def test_ignore_current_fails(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_implant_id = client.mk_eve_implant()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_duration=True),
        passing=[],
        failing=[eve_implant_id])
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_duration=True),
        ignore_current_fails=True,
        passing=[eve_implant_id],
        failing=[])
