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
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_mod])
    eve_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_module(type_id=eve_item_id, state=consts.ApiModuleState.offline)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_item.effects[eve_effect_id].running is True
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance
    with check_no_field():
        api_item.effect_mode_overrides  # ruff:ignore[useless-expression]
    # Action
    api_item.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_item.effects[eve_effect_id].running is False
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.force_stop
    assert len(api_item.effect_mode_overrides) == 1
    assert api_item.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_stop
    # Action
    api_item.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_item.effects[eve_effect_id].running is True
    assert api_item.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance
    with check_no_field():
        api_item.effect_mode_overrides  # ruff:ignore[useless-expression]


def test_skill(client, consts):
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    api_skill.update()
    assert api_skill.effects[eve_effect_id].running is True
    assert api_skill.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance
    # Action
    api_skill.change_skill(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    api_skill.update()
    assert api_skill.effects[eve_effect_id].running is False
    assert api_skill.effects[eve_effect_id].mode == consts.ApiEffMode.force_stop
    # Action
    api_skill.change_skill(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    api_skill.update()
    assert api_skill.effects[eve_effect_id].running is True
    assert api_skill.effects[eve_effect_id].mode == consts.ApiEffMode.full_compliance


def test_skill_level(client, consts):
    # Effect which applies skill level to an attribute of the skill is stopped, and what the skill
    # applies to other items through that attribute has to follow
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
    assert api_skill.update().attrs[eve_affector_attr_id].modified == approx(20)
    # Action
    api_skill.change_skill(effect_modes={eve_own_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(105)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.initial_str == approx(5)
    assert api_mod.affectors.one().item_id == api_skill.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    assert api_skill.update().attrs[eve_affector_attr_id].modified == approx(5)
    # Action - level does not matter while the effect which applies it is stopped
    api_skill.change_skill(level=2)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(105)
    # Action
    api_skill.change_skill(effect_modes={eve_own_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_skill.update().attrs[eve_affector_attr_id].modified == approx(10)
