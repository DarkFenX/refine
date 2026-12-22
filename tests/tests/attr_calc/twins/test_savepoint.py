from fw import approx


def test_add(client, consts):
    # A module added after a savepoint shares values with equal modules; after the rollback, values
    # of the modules and ships they project onto still follow changes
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
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_module3 = api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=eve_module_id,
            state=consts.ApiModuleState.active)
        api_module3_info = api_sol_batch.get_item_info(item_id=api_module3.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.change_skill(item_id=api_skill.id, level=3)
        api_ship1_info = api_sol_batch.get_item_info(item_id=api_tgt_ship1.id, item_mode=consts.ApiItemInfoMode.full)
        api_ship2_info = api_sol_batch.get_item_info(item_id=api_tgt_ship2.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
    # Verification
    assert api_module3_info.attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_ship1_info.attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_ship2_info.attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_module1.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-20)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)


def test_charge(client, consts):
    # A module gets another charge after a savepoint, which separates it from an equal module;
    # after the rollback, values of both modules still follow changes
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
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge1_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 10},
        eff_ids=[eve_charge_effect_id],
        srqs={eve_srq_id: 1})
    eve_charge2_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 25},
        eff_ids=[eve_charge_effect_id],
        srqs={eve_srq_id: 1})
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module2.id, charge_type_id=eve_charge2_id)
        api_module1_info = api_sol_batch.get_item_info(item_id=api_module1.id, item_mode=consts.ApiItemInfoMode.full)
        api_module2_info = api_sol_batch.get_item_info(item_id=api_module2.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
    # Verification
    assert api_module1_info.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2_info.attrs[eve_affectee_attr_id].modified == approx(150)
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(110)


def test_state(client, consts):
    # A module stops its effect after a savepoint, which separates it from an equal module; after
    # the rollback, values of the modules and ships they project onto still follow changes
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
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module2.id, state=consts.ApiModuleState.online)
        api_sol_batch.change_skill(item_id=api_skill.id, level=3)
        api_ship1_info = api_sol_batch.get_item_info(item_id=api_tgt_ship1.id, item_mode=consts.ApiItemInfoMode.full)
        api_ship2_info = api_sol_batch.get_item_info(item_id=api_tgt_ship2.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
    # Verification
    assert api_ship1_info.attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_ship2_info.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(80)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(80)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().attrs[eve_affector_attr_id].modified == approx(-10)
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-10)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)
