from fw import approx


def test_ship_switch(client, consts):
    # Regular skills, skills which are disabled and ones with effect mode overrides are processed in
    # different ways. Whatever happens to a ship, all of them have to affect what they should
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    # The first effect runs by default, the second one does not
    eve_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_mod])
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_regular_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 1}, eff_ids=[eve_effect1_id])
    eve_disabled_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 2}, eff_ids=[eve_effect1_id])
    eve_default_run_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 4}, eff_ids=[eve_effect1_id])
    eve_default_stop_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 8}, eff_ids=[eve_effect1_id])
    eve_active_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 16}, eff_ids=[eve_effect2_id])
    eve_active_run_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 32}, eff_ids=[eve_effect2_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    eve_ship_id = client.mk_eve_ship()
    eve_struct_id = client.mk_eve_struct()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_regular_id, level=5)
    api_disabled = api_fit.add_skill(type_id=eve_disabled_id, level=5)
    api_disabled.change_skill(state=False)
    api_default_run = api_fit.add_skill(type_id=eve_default_run_id, level=5)
    api_default_run.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.force_run})
    api_default_stop = api_fit.add_skill(type_id=eve_default_stop_id, level=5)
    api_default_stop.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    api_fit.add_skill(type_id=eve_active_id, level=5)
    api_active_run = api_fit.add_skill(type_id=eve_active_run_id, level=5)
    api_active_run.change_skill(effect_modes={eve_effect2_id: consts.ApiEffMode.force_run})
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(137)
    # Action
    api_ship.change_ship(type_id=eve_struct_id)
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_ship.change_ship(type_id=eve_ship_id)
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(137)
    # Action
    api_ship.remove()
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action - what is running changes without a ship
    api_disabled.change_skill(state=True)
    api_default_run.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    api_default_stop.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.full_compliance})
    api_active_run.change_skill(effect_modes={eve_effect2_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_module.update().attrs[eve_affectee_attr_id].modified == approx(111)
