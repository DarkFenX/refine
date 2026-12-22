from fw import approx


def test_fits(client, consts):
    # Equal modules share values only within their fit
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 10}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit1.add_skill(type_id=eve_skill_id, level=2)
    api_module11 = api_fit1.add_module(type_id=eve_module_id)
    api_module12 = api_fit1.add_module(type_id=eve_module_id)
    api_fit2 = api_sol.create_fit()
    api_fit2.set_ship(type_id=eve_ship_id)
    api_fit2.add_skill(type_id=eve_skill_id, level=3)
    api_module21 = api_fit2.add_module(type_id=eve_module_id)
    api_module22 = api_fit2.add_module(type_id=eve_module_id)
    # Verification
    assert api_module11.update().attrs[eve_affectee_attr_id].modified == approx(20)
    assert api_module12.update().attrs[eve_affectee_attr_id].modified == approx(20)
    assert api_module21.update().attrs[eve_affectee_attr_id].modified == approx(30)
    assert api_module22.update().attrs[eve_affectee_attr_id].modified == approx(30)
    # Action
    api_skill1.change_skill(level=4)
    # Verification
    assert api_module11.update().attrs[eve_affectee_attr_id].modified == approx(40)
    assert api_module12.update().attrs[eve_affectee_attr_id].modified == approx(40)
    assert api_module21.update().attrs[eve_affectee_attr_id].modified == approx(30)
    assert api_module22.update().attrs[eve_affectee_attr_id].modified == approx(30)


def test_remove_add(client, consts):
    # Equal modules share values. Removing the first one, whose values the others used, and adding
    # another one leaves values and ships they project onto correct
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
    api_module1.remove()
    api_skill.change_skill(level=3)
    # Verification
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(70)
    # Action
    api_module3 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module3.change_module(add_proj_item_ids=[api_tgt_ship1.id])
    # Verification
    assert api_module2.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_module3.update().attrs[eve_affector_attr_id].modified == approx(-30)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(70)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(70)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(90)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action
    api_module2.remove()
    api_skill.change_skill(level=4)
    # Verification
    assert api_module3.update().attrs[eve_affector_attr_id].modified == approx(-40)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr_id].modified == approx(60)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr_id].modified == approx(100)
