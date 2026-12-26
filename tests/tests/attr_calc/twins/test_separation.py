from fw import approx


def test_drone_projectee(client, consts):
    # Equal drones share values until something projects onto one of them, also while the
    # projected effect is not running; once nothing does, they share values again
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.own_srq,
        loc=consts.EveModLoc.char,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_tgt_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_tgt_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, mod_info=[eve_tgt_mod])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: -50},
        eff_ids=[eve_tgt_effect_id],
        defeff_id=eve_tgt_effect_id)
    eve_drone_id = client.mk_eve_drone(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_module = api_src_fit.add_module(type_id=eve_module_id)
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(200)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_module.change_module(add_proj_item_ids=[api_drone1.id])
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(200)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module.change_module(state=consts.ApiModuleState.active)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(50)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_module.change_module(state=consts.ApiModuleState.offline)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(200)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_module.change_module(rm_proj_item_ids=[api_drone1.id])
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(200)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_drone1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_drone2.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_fighter_count(client, consts):
    # Equal fighter squads share values only while their counts are equal
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_size)
    eve_max_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_count_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_fighter_id = client.mk_eve_fighter(
        attrs={eve_count_attr_id: 1, eve_max_count_attr_id: 9, eve_affectee_attr_id: 10},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    # Verification
    api_fighter1.update()
    assert api_fighter1.attrs[eve_count_attr_id].modified == approx(9)
    assert api_fighter1.attrs[eve_affectee_attr_id].modified == approx(90)
    api_fighter2.update()
    assert api_fighter2.attrs[eve_count_attr_id].modified == approx(9)
    assert api_fighter2.attrs[eve_affectee_attr_id].modified == approx(90)
    # Action
    api_fighter2.change_fighter(count_override=5)
    # Verification
    api_fighter1.update()
    assert api_fighter1.attrs[eve_count_attr_id].modified == approx(9)
    assert api_fighter1.attrs[eve_affectee_attr_id].modified == approx(90)
    api_fighter2.update()
    assert api_fighter2.attrs[eve_count_attr_id].modified == approx(5)
    assert api_fighter2.attrs[eve_affectee_attr_id].modified == approx(50)
    # Action
    api_fighter2.change_fighter(count_override=None)
    # Verification
    assert api_fighter1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_fighter2.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action
    api_fighter1.change_fighter(count_override=3)
    # Verification
    api_fighter1.update()
    assert api_fighter1.attrs[eve_count_attr_id].modified == approx(3)
    assert api_fighter1.attrs[eve_affectee_attr_id].modified == approx(30)
    api_fighter2.update()
    assert api_fighter2.attrs[eve_count_attr_id].modified == approx(9)
    assert api_fighter2.attrs[eve_affectee_attr_id].modified == approx(90)


def test_module_effect_mode(client, consts):
    # Equal modules share values only while their effect modes are equal
    eve_affector_attr1_id = client.mk_eve_attr()
    eve_affector_attr2_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr1_id,
        affectee_attr_id=eve_affectee_attr1_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr2_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod2])
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_affector_attr1_id: 20,
            eve_affector_attr2_id: 50,
            eve_affectee_attr1_id: 100,
            eve_affectee_attr2_id: 100},
        eff_ids=[eve_effect1_id, eve_effect2_id],
        defeff_id=eve_effect2_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module1.update()
    assert api_module1.attrs[eve_affectee_attr1_id].modified == approx(120)
    assert api_module1.attrs[eve_affectee_attr2_id].modified == approx(100)
    api_module2.update()
    assert api_module2.attrs[eve_affectee_attr1_id].modified == approx(120)
    assert api_module2.attrs[eve_affectee_attr2_id].modified == approx(100)
    # Action
    api_module2.change_module(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr1_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr1_id].modified == approx(100)
    # Action
    api_module2.change_module(effect_modes={
        eve_effect1_id: consts.ApiEffMode.full_compliance,
        eve_effect2_id: consts.ApiEffMode.force_run})
    # Verification
    api_module1.update()
    assert api_module1.attrs[eve_affectee_attr1_id].modified == approx(120)
    assert api_module1.attrs[eve_affectee_attr2_id].modified == approx(100)
    api_module2.update()
    assert api_module2.attrs[eve_affectee_attr1_id].modified == approx(120)
    assert api_module2.attrs[eve_affectee_attr2_id].modified == approx(150)
    # Action
    api_module2.change_module(effect_modes={eve_effect2_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr2_id].modified == approx(100)
    assert api_module2.update().attrs[eve_affectee_attr2_id].modified == approx(100)


def test_module_effect_mode_many(client, consts):
    # Effect modes of the first 16 effects are compared, items with a change past them do not share
    # values
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_ids = [client.mk_eve_attr() for _ in range(20)]
    eve_effect_ids = [
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.item,
            loc=consts.EveModLoc.item,
            op=consts.EveModOp.post_percent,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_affectee_attr_id)])
        for eve_affectee_attr_id in eve_affectee_attr_ids]
    eve_module_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20, **dict.fromkeys(eve_affectee_attr_ids, 100)},
        eff_ids=eve_effect_ids)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id)
    for eve_effect_id, eve_affectee_attr_id in zip(eve_effect_ids, eve_affectee_attr_ids, strict=True):
        # Verification
        assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
        assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
        # Action
        api_module2.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
        # Verification
        assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
        assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
        # Action
        api_module2.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})


def test_module_state(client, consts):
    # Equal modules share values only while their states are equal; the module which was added
    # first is separated too
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_module2.change_module(state=consts.ApiModuleState.online)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module2.change_module(state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_module1.change_module(state=consts.ApiModuleState.offline)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
