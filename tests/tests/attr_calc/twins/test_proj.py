from fw import approx


def test_drone(client, consts):
    # Equal drones share values and project onto different ships. A change of the shared value is
    # seen by one drone, so the other drone's ship has to be updated through it, also after the
    # drones are separated and joined again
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
        affectee_attr_id=eve_affector_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_tgt_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_tgt_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, mod_info=[eve_tgt_mod])
    eve_drone_id = client.mk_eve_drone(
        attrs={eve_affector_attr_id: -10},
        eff_ids=[eve_tgt_effect_id],
        defeff_id=eve_tgt_effect_id,
        srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_tgt_fit1 = api_sol.create_fit()
    api_tgt_ship1 = api_tgt_fit1.set_ship(type_id=eve_ship_id)
    api_tgt_fit2 = api_sol.create_fit()
    api_tgt_ship2 = api_tgt_fit2.set_ship(type_id=eve_ship_id)
    api_drone1.change_drone(add_proj_item_ids=[api_tgt_ship1.id])
    api_drone2.change_drone(add_proj_item_ids=[api_tgt_ship2.id])
    # Verification
    assert api_drone1.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_drone2.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    api_skill.change_skill(level=4)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(60)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(60)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action - the second drone stops its effect, which separates it from the first one
    api_drone2.change_drone(state=consts.ApiMinionState.in_space)
    api_skill.change_skill(level=3)
    # Verification
    assert api_drone1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_drone2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_drone2.change_drone(state=consts.ApiMinionState.engaging)
    # Verification
    assert api_drone1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_drone2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(70)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)


def test_fighter(client, consts):
    # Equal fighter squads share values and project onto different ships. A change of the shared
    # value is seen by one squad, so the other squad's ship has to be updated through it, also after
    # the squads are separated and joined again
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
        affectee_attr_id=eve_affector_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_tgt_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_tgt_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, mod_info=[eve_tgt_mod])
    eve_fighter_id = client.mk_eve_fighter(
        attrs={eve_affector_attr_id: -10},
        eff_ids=[eve_tgt_effect_id],
        defeff_id=eve_tgt_effect_id,
        srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_tgt_fit1 = api_sol.create_fit()
    api_tgt_ship1 = api_tgt_fit1.set_ship(type_id=eve_ship_id)
    api_tgt_fit2 = api_sol.create_fit()
    api_tgt_ship2 = api_tgt_fit2.set_ship(type_id=eve_ship_id)
    api_fighter1.change_fighter(add_proj_item_ids=[api_tgt_ship1.id])
    api_fighter2.change_fighter(add_proj_item_ids=[api_tgt_ship2.id])
    # Verification
    assert api_fighter1.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_fighter2.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    api_skill.change_skill(level=4)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(60)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(60)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action - the second squad stops its effect, which separates it from the first one
    api_fighter2.change_fighter(state=consts.ApiMinionState.in_space)
    api_skill.change_skill(level=3)
    # Verification
    assert api_fighter1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_fighter2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_fighter2.change_fighter(state=consts.ApiMinionState.engaging)
    # Verification
    assert api_fighter1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_fighter2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(70)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)


def test_module(client, consts):
    # Equal modules share values and project onto different ships. A change of the shared value is
    # seen by one module, so the other module's ship has to be updated through it, also after the
    # modules are separated and joined again
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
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
        attrs={eve_affector_attr_id: -10},
        eff_ids=[eve_tgt_effect_id],
        defeff_id=eve_tgt_effect_id,
        srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_tgt_fit1 = api_sol.create_fit()
    api_tgt_ship1 = api_tgt_fit1.set_ship(type_id=eve_ship_id)
    api_tgt_fit2 = api_sol.create_fit()
    api_tgt_ship2 = api_tgt_fit2.set_ship(type_id=eve_ship_id)
    api_module1.change_module(add_proj_item_ids=[api_tgt_ship1.id])
    api_module2.change_module(add_proj_item_ids=[api_tgt_ship2.id])
    # Verification
    assert api_module1.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    api_skill.change_skill(level=4)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(60)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(60)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action - the second module stops its effect, which separates it from the first one
    api_module2.change_module(state=consts.ApiModuleState.online)
    api_skill.change_skill(level=3)
    # Verification
    assert api_module1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module2.change_module(state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(70)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
