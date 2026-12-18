from fw import approx, check_no_field


def test_normal(client, consts):
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_module(type_id=eve_item_id, state=consts.ApiModuleState.offline)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_item.effects[eve_effect_id].running is False
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance
    with check_no_field():
        api_item.effect_mode_overrides  # ruff:ignore[useless-expression]
    # Action
    api_item.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_item.effects[eve_effect_id].running is True
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.force_run
    assert len(api_item.effect_mode_overrides) == 1
    assert api_item.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run
    # Action
    api_item.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_item.effects[eve_effect_id].running is False
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance
    with check_no_field():
        api_item.effect_mode_overrides  # ruff:ignore[useless-expression]
    # Action
    api_item.change_module(
        state=consts.ApiModuleState.disabled,
        effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_item.effects[eve_effect_id].running is True
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.force_run
    assert len(api_item.effect_mode_overrides) == 1
    assert api_item.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run


def test_skill(client, consts):
    # Disabled skill applies nothing, unless its effect is forced to run
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_own_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_own_effect_id = client.mk_eve_effect(mod_info=[eve_own_mod])
    eve_ship_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_ship_effect_id = client.mk_eve_effect(mod_info=[eve_ship_mod])
    eve_skill_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 5},
        eff_ids=[eve_own_effect_id, eve_ship_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=4)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(state=False)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    api_skill.update()
    assert api_skill.effects[eve_own_effect_id].running is False
    assert api_skill.effects[eve_ship_effect_id].running is False
    # Action - only the effect which affects the ship runs, so level is not applied
    api_skill.change_skill(effect_modes={eve_ship_effect_id: consts.ApiEffMode.force_run})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(105)
    api_skill.update()
    assert api_skill.effects[eve_own_effect_id].running is False
    assert api_skill.effects[eve_ship_effect_id].running is True
    # Action
    api_skill.change_skill(effect_modes={eve_own_effect_id: consts.ApiEffMode.force_run})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(state=True, effect_modes={
        eve_own_effect_id: consts.ApiEffMode.full_compliance,
        eve_ship_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(110)
