"""
Modifications applied by skills overlap only when they come from the same skill, the same attribute
of it, and have the same operator.
"""

from fw import approx, check_no_field


def test_different_skills_same_effect(client, consts):
    # Reflects currently real EVE scenario: lots of skills share an effect, and apply the same
    # attribute through it
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill1_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=5)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2
    for api_skill in (api_skill1, api_skill2):
        api_mod = api_ship.mods.find_by_affector_item(
            affectee_attr_id=eve_affectee_attr_id,
            affector_item_id=api_skill.id).one()
        assert api_mod.op == consts.ApiModOp.post_percent
        assert api_mod.initial_str == approx(20)
        assert api_mod.stacking_mult is None
        assert api_mod.applied_str == approx(20)
        assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_different_skills_same_effect_overrides(client, consts):
    # Skills with effect mode overrides have strength of their modifiers resolved another way, which
    # should not change how overlaps are detected
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_other_effect_id = client.mk_eve_effect()
    eve_skill1_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id, eve_other_effect_id])
    eve_skill2_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id, eve_other_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit.add_skill(
        type_id=eve_skill1_id,
        level=5,
        effect_modes={eve_other_effect_id: consts.ApiEffMode.force_stop})
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=5)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2
    for api_skill in (api_skill1, api_skill2):
        api_mod = api_ship.mods.find_by_affector_item(
            affectee_attr_id=eve_affectee_attr_id,
            affector_item_id=api_skill.id).one()
        assert api_mod.initial_str == approx(20)
        assert api_mod.applied_str == approx(20)
        assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_different_skills_level(client, consts):
    # Reflects currently real EVE scenario: skills which modify an attribute by their level
    # directly, all of them through the same attribute
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill1_id = client.mk_eve_skill(eff_ids=[eve_effect1_id])
    eve_skill2_id = client.mk_eve_skill(eff_ids=[eve_effect2_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit.add_skill(type_id=eve_skill1_id, level=2)
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=3)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(600)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2
    api_mod1 = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_skill1.id).one()
    assert api_mod1.op == consts.ApiModOp.post_mul
    assert api_mod1.initial_str == approx(2)
    assert api_mod1.applied_str == approx(2)
    assert api_mod1.affectors.one().attr_id == eve_affector_attr_id
    api_mod2 = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_skill2.id).one()
    assert api_mod2.op == consts.ApiModOp.post_mul
    assert api_mod2.initial_str == approx(3)
    assert api_mod2.applied_str == approx(3)
    assert api_mod2.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_skill1.change_skill(level=4)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(1200)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2


def test_same_skill_attr_different_effects(client, consts):
    # Skill counterpart of the scenario where one item applies the same attribute through different
    # effects: modification is applied only once, unless there is something else in one of
    # combinations it is a part of. This is a guess based on implant behavior, and skills + implants
    # likely being part of the brain-in-the-box implementation
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_skill_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_other_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect1_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_module.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().item_id == api_skill.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_skill.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_module.mods[eve_affectee_attr_id].one()
    assert api_mod.initial_str == approx(20)
    assert api_mod.affectors.one().item_id == api_skill.id
    # Action
    api_skill.change_skill(effect_modes={eve_effect2_id: consts.ApiEffMode.force_stop})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_module.mods  # ruff:ignore[useless-expression]
    # Action
    api_skill.change_skill(effect_modes={
        eve_effect1_id: consts.ApiEffMode.full_compliance,
        eve_effect2_id: consts.ApiEffMode.full_compliance})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(120)
    assert len(api_module.mods[eve_affectee_attr_id]) == 1
    # Action
    api_fit.add_skill(type_id=eve_other_skill_id, level=5)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(216)
    assert len(api_module.mods[eve_affectee_attr_id]) == 3


def test_same_skill_different_attrs(client, consts):
    # Skill counterpart of the scenario where one item applies different attributes through
    # different effects: both modifications are applied
    eve_affector_attr1_id = client.mk_eve_attr()
    eve_affector_attr2_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr1_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr2_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_skill_id = client.mk_eve_skill(
        attrs={eve_affector_attr1_id: 20, eve_affector_attr2_id: 20},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2
    for eve_affector_attr_id in (eve_affector_attr1_id, eve_affector_attr2_id):
        api_mod = api_ship.mods.find_by_affector_attr(
            affectee_attr_id=eve_affectee_attr_id,
            affector_attr_id=eve_affector_attr_id).one()
        assert api_mod.op == consts.ApiModOp.post_percent
        assert api_mod.initial_str == approx(20)
        assert api_mod.stacking_mult is None
        assert api_mod.applied_str == approx(20)
        assert api_mod.affectors.one().item_id == api_skill.id
    # Action
    api_skill.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.initial_str == approx(20)
    assert api_mod.affectors.one().item_id == api_skill.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr2_id
    # Action
    api_skill.change_skill(effect_modes={eve_effect1_id: consts.ApiEffMode.full_compliance})
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2


def test_same_skill_different_fits(client, consts):
    # Modifiers of a skill are the same for all fits, and get the fit only when they are applied.
    # Check that each fit gets strength and affector of its own skill
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_own_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_ship_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_own_mod, eve_ship_mod])
    eve_other_effect_id = client.mk_eve_effect()
    eve_skill_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 5},
        eff_ids=[eve_effect_id, eve_other_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit2 = api_sol.create_fit()
    api_ship1 = api_fit1.set_ship(type_id=eve_ship_id)
    api_ship2 = api_fit2.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit1.add_skill(type_id=eve_skill_id, level=2)
    api_skill2 = api_fit2.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_ship1.update()
    assert api_ship1.attrs[eve_affectee_attr_id].modified == approx(110)
    api_mod1 = api_ship1.mods[eve_affectee_attr_id].one()
    assert api_mod1.applied_str == approx(10)
    assert api_mod1.affectors.one().item_id == api_skill1.id
    api_ship2.update()
    assert api_ship2.attrs[eve_affectee_attr_id].modified == approx(125)
    api_mod2 = api_ship2.mods[eve_affectee_attr_id].one()
    assert api_mod2.applied_str == approx(25)
    assert api_mod2.affectors.one().item_id == api_skill2.id
    # Action
    api_skill2.change_skill(level=1)
    # Verification
    api_ship1.update()
    assert api_ship1.attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_ship1.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill1.id
    api_ship2.update()
    assert api_ship2.attrs[eve_affectee_attr_id].modified == approx(105)
    assert api_ship2.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill2.id
    # Action - strength of a skill with effect mode overrides is resolved another way
    api_skill1.change_skill(effect_modes={eve_other_effect_id: consts.ApiEffMode.force_stop})
    api_skill1.change_skill(level=4)
    # Verification
    api_ship1.update()
    assert api_ship1.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_ship1.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill1.id
    api_ship2.update()
    assert api_ship2.attrs[eve_affectee_attr_id].modified == approx(105)
    assert api_ship2.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill2.id
    # Action
    api_skill1.remove()
    # Verification
    api_ship1.update()
    assert api_ship1.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_ship1.mods  # ruff:ignore[useless-expression]
    api_ship2.update()
    assert api_ship2.attrs[eve_affectee_attr_id].modified == approx(105)
    assert api_ship2.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill2.id


def test_skill_and_item(client, consts):
    # A skill and an item which use the same effect and attribute are different sources
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 2
    for api_item in (api_skill, api_implant):
        api_mod = api_ship.mods.find_by_affector_item(
            affectee_attr_id=eve_affectee_attr_id,
            affector_item_id=api_item.id).one()
        assert api_mod.op == consts.ApiModOp.post_percent
        assert api_mod.initial_str == approx(20)
        assert api_mod.applied_str == approx(20)
        assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_skills_and_items(client, consts):
    # A skill and an item should never look like the same source. Several of each are used to get
    # different combinations of what identifies them inside the library
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_ids = [
        client.mk_eve_skill(attrs={eve_affector_attr_id: 10}, eff_ids=[eve_effect_id])
        for _ in range(6)]
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 10}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_items = []
    for eve_skill_id in eve_skill_ids:
        api_items.extend((
            api_fit.add_implant(type_id=eve_implant_id),
            api_fit.add_skill(type_id=eve_skill_id, level=5)))
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(100 * 1.1 ** 12)
    assert len(api_ship.mods[eve_affectee_attr_id]) == 12
    for api_item in api_items:
        api_mod = api_ship.mods.find_by_affector_item(
            affectee_attr_id=eve_affectee_attr_id,
            affector_item_id=api_item.id).one()
        assert api_mod.initial_str == approx(10)
        assert api_mod.applied_str == approx(10)
