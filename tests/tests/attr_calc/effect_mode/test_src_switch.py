from fw import approx, check_no_field


def test_src_switch(client, consts):
    # Internally, effects are usually tracked by keys, which don't exist unless effect exists in
    # source data; for effect mode setting to work when effect doesn't exist, there is extra logic,
    # here we check basics of it
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d2])
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d2])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(datas=[eve_d2], cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_item_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_item(datas=[eve_d1], id_=eve_item_id)
    client.mk_eve_item(
        datas=[eve_d2],
        id_=eve_item_id,
        attrs={eve_affector_attr_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_normal = api_fit.add_rig(type_id=eve_item_id)
    api_mutable = api_fit.add_module(type_id=eve_item_id, state=consts.ApiModuleState.offline)
    # Verification
    api_normal.update()
    with check_no_field():
        api_normal.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_normal.effects  # ruff:ignore[useless-expression]
    with check_no_field():
        api_normal.effect_mode_overrides  # ruff:ignore[useless-expression]
    api_mutable.update()
    with check_no_field():
        api_mutable.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_mutable.effects  # ruff:ignore[useless-expression]
    with check_no_field():
        api_mutable.effect_mode_overrides  # ruff:ignore[useless-expression]
    # Action
    api_normal.change_rig(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    api_mutable.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_normal.update()
    with check_no_field():
        api_normal.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_normal.effects  # ruff:ignore[useless-expression]
    assert len(api_normal.effect_mode_overrides) == 1
    assert api_normal.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run
    api_mutable.update()
    with check_no_field():
        api_mutable.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_mutable.effects  # ruff:ignore[useless-expression]
    assert len(api_mutable.effect_mode_overrides) == 1
    assert api_mutable.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_normal.update()
    assert api_normal.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_normal.effects[eve_effect_id].running is True
    assert api_normal.effects[eve_effect_id].mode == consts.ApiEffMode.force_run
    assert len(api_normal.effect_mode_overrides) == 1
    assert api_normal.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run
    api_mutable.update()
    assert api_mutable.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_mutable.effects[eve_effect_id].running is True
    assert api_mutable.effects[eve_effect_id].mode == consts.ApiEffMode.force_run
    assert len(api_mutable.effect_mode_overrides) == 1
    assert api_mutable.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run


def test_skill(client, consts):
    # Overrides of a skill are stored for any effect, but matter only when current source has it.
    # What a skill does without overrides depends on the source as well: there is no effect in the
    # 1st one, the effect runs by default in the 2nd one, and does not in the 3rd one
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_d3 = client.mk_eve_data()
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2, eve_d3])
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2, eve_d3])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(datas=[eve_d2], cat_id=consts.EveEffCat.passive, mod_info=[eve_mod])
    client.mk_eve_effect(datas=[eve_d3], id_=eve_effect_id, cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_skill_id = client.alloc_item_id(datas=[eve_d1, eve_d2, eve_d3])
    client.mk_eve_skill(datas=[eve_d1], id_=eve_skill_id, attrs={eve_affector_attr_id: 20})
    client.mk_eve_skill(
        datas=[eve_d2, eve_d3],
        id_=eve_skill_id,
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(datas=[eve_d1, eve_d2, eve_d3], attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_skill.change_skill(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    api_skill.update()
    assert len(api_skill.effect_mode_overrides) == 1
    assert api_skill.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_stop
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_skill.change_skill(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    api_skill.update()
    assert len(api_skill.effect_mode_overrides) == 1
    assert api_skill.effect_mode_overrides[eve_effect_id] == consts.ApiEffMode.force_run
    # Action
    api_sol.change_src(data=eve_d3)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(120)
