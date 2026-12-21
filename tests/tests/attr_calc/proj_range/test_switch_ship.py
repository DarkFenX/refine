from fw import approx


def test_outgoing(client, consts):
    # Check that range of projections follows ship of the fit, no matter which one it is
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_optimal_attr_id = client.mk_eve_attr()
    eve_falloff_attr_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr1_id)
    eve_effect1_id = client.mk_eve_effect(
        id_=consts.UtilEffect.tgt_normal1,
        cat_id=consts.EveEffCat.target,
        range_attr_id=eve_optimal_attr_id,
        falloff_attr_id=eve_falloff_attr_id,
        mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_effect2_id = client.mk_eve_effect(
        id_=consts.UtilEffect.tgt_normal2,
        cat_id=consts.EveEffCat.target,
        range_attr_id=eve_optimal_attr_id,
        falloff_attr_id=eve_falloff_attr_id,
        mod_info=[eve_mod2])
    eve_act_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.activates_charge, cat_id=consts.EveEffCat.active)
    eve_affector_module_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: -85, eve_optimal_attr_id: 1000, eve_falloff_attr_id: 10000},
        eff_ids=[eve_act_effect_id, eve_effect1_id],
        defeff_id=eve_act_effect_id)
    eve_affector_charge_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: -85, eve_optimal_attr_id: 1000, eve_falloff_attr_id: 10000},
        eff_ids=[eve_effect2_id],
        defeff_id=eve_effect2_id)
    eve_affector_ship_id = client.mk_eve_ship()
    eve_affectee_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr1_id: 500, eve_affectee_attr2_id: 500})
    client.create_sources()
    api_sol = client.create_sol()
    api_affector_fit = api_sol.create_fit()
    api_affector_fit.set_ship(type_id=eve_affector_ship_id, coordinates=(10000, 0, 0))
    api_affector_module = api_affector_fit.add_module(
        type_id=eve_affector_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_affector_charge_id)
    api_affector_module.change_module(effect_modes={eve_effect1_id: consts.ApiEffMode.state_compliance})
    api_affectee_fit = api_sol.create_fit()
    api_affectee_ship = api_affectee_fit.set_ship(type_id=eve_affectee_ship_id, coordinates=(11000, 0, 0))
    api_affector_module.change_module(add_proj_item_ids=[api_affectee_ship.id])
    # Verification
    assert api_affector_module.update().projs[api_affectee_ship.id] == (approx(1000), approx(1000))
    api_affectee_ship.update()
    assert api_affectee_ship.attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_affectee_ship.attrs[eve_affectee_attr2_id].modified == approx(75)
    # Action
    api_affector_ship = api_affector_fit.set_ship(type_id=eve_affector_ship_id, coordinates=(-10000, 0, 0))
    # Verification
    assert api_affector_module.update().projs[api_affectee_ship.id] == (approx(21000), approx(21000))
    api_affectee_ship.update()
    assert api_affectee_ship.attrs[eve_affectee_attr1_id].modified == approx(473.4375)
    assert api_affectee_ship.attrs[eve_affectee_attr2_id].modified == approx(473.4375)
    # Action
    api_affector_ship.remove()
    # Verification - without ship, range is calculated from the center of coordinates
    assert api_affector_module.update().projs[api_affectee_ship.id] == (approx(11000), approx(11000))
    api_affectee_ship.update()
    assert api_affectee_ship.attrs[eve_affectee_attr1_id].modified == approx(287.5)
    assert api_affectee_ship.attrs[eve_affectee_attr2_id].modified == approx(287.5)
    # Action
    api_affector_fit.set_ship(type_id=eve_affector_ship_id, coordinates=(10000, 0, 0))
    # Verification
    assert api_affector_module.update().projs[api_affectee_ship.id] == (approx(1000), approx(1000))
    api_affectee_ship.update()
    assert api_affectee_ship.attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_affectee_ship.attrs[eve_affectee_attr2_id].modified == approx(75)
