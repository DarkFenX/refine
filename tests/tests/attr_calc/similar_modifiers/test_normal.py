from fw import approx


def test_same_item_different_effects_attrs(client, consts):
    # Reflects currently real EVE scenario: 2 different skills affect 2 separate attributes on
    # capital ships, which, in turn, affect ship agility via 2 different on-ship effects
    eve_affector_attr1_id = client.mk_eve_attr()
    eve_affector_attr2_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr1_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr2_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_ship_id = client.mk_eve_ship(
        attrs={eve_affector_attr1_id: 20, eve_affector_attr2_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_item.mods[eve_affectee_attr_id]) == 2
    api_mod1 = api_item.mods[eve_affectee_attr_id].find_by_affector_attr(affector_attr_id=eve_affector_attr1_id).one()
    assert api_mod1.op == consts.ApiModOp.post_percent
    assert api_mod1.initial_str == approx(20)
    assert api_mod1.stacking_mult is None
    assert api_mod1.applied_str == approx(20)
    api_mod2 = api_item.mods[eve_affectee_attr_id].find_by_affector_attr(affector_attr_id=eve_affector_attr2_id).one()
    assert api_mod2.op == consts.ApiModOp.post_percent
    assert api_mod2.initial_str == approx(20)
    assert api_mod2.stacking_mult is None
    assert api_mod2.applied_str == approx(20)


def test_same_item_different_effects_attrs_switching(client, consts):
    # This case is theoretical. We just check that our calculation core properly registers/
    # unregisters affectors, ignoring modifier keys which are needed for some tests in this module
    # to work. If it would not register properly and used the same keys as logic above it, after
    # disabling one of effects attr value would revert to its base value
    eve_affector_attr1_id = client.mk_eve_attr()
    eve_affector_attr2_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr1_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr2_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod2])
    eve_item_id = client.mk_eve_item(
        attrs={eve_affector_attr1_id: 20, eve_affector_attr2_id: 20, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect1_id, eve_effect2_id],
        defeff_id=eve_effect2_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_module(type_id=eve_item_id, state=consts.ApiModuleState.offline)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr1_id
    # Action
    api_item.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(144)
    assert len(api_item.mods[eve_affectee_attr_id]) == 2
    api_mod1 = api_item.mods[eve_affectee_attr_id].find_by_affector_attr(affector_attr_id=eve_affector_attr1_id).one()
    assert api_mod1.op == consts.ApiModOp.post_percent
    assert api_mod1.initial_str == approx(20)
    assert api_mod1.stacking_mult is None
    assert api_mod1.applied_str == approx(20)
    api_mod2 = api_item.mods[eve_affectee_attr_id].find_by_affector_attr(affector_attr_id=eve_affector_attr2_id).one()
    assert api_mod2.op == consts.ApiModOp.post_percent
    assert api_mod2.initial_str == approx(20)
    assert api_mod2.stacking_mult is None
    assert api_mod2.applied_str == approx(20)
    # Action
    api_item.change_module(state=consts.ApiModuleState.offline)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr1_id


def test_same_item_attr_different_effects(client, consts):
    # Reflects currently real EVE scenario: capital hull repair systems have both capital and
    # sub-capital repair systems skills in their direct requirements. There are some items which
    # affect both (e.g. nanobot accelerator rigs). Despite having two different effects,
    # modification is applied only once in game. Tested on Tranquility on 2026-12-29 on a docked
    # Hubris, using Capital Hull Repairer II and t2 capital nanobot accelerator
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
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
    eve_affector_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_affectee_item_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_rig(type_id=eve_affector_item_id)
    api_item = api_fit.add_module(type_id=eve_affectee_item_id, rack=consts.Rack.mid)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_same_item_attr_same_effect(client, consts):
    # Tested on Tranquility on 2026-12-30 in space, Helios increases virus strength of dual-action
    # analyzers (with two different skill requirements) like Zeugma only once: 30 + 10 = 40, even
    # though its effect has two modifiers, one for each skill requirement
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mods = [
        client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc_srq,
            loc=consts.EveModLoc.ship,
            srq=eve_srq_id,
            op=consts.EveModOp.mod_add,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_affectee_attr_id)
        for eve_srq_id in (eve_srq1_id, eve_srq2_id)]
    eve_effect_id = client.mk_eve_effect(mod_info=eve_mods)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affector_attr_id: 10}, eff_ids=[eve_effect_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 30},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(40)
    api_mod = api_module.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_add
    assert api_mod.initial_str == approx(10)
    assert api_mod.applied_str == approx(10)
    assert api_mod.affectors.one().item_id == api_ship.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_same_item_attr_different_effects_switch(client, consts):
    # This case is theoretical. We just check that our calculation core properly registers/
    # unregisters affectors, ignoring modifier keys which are needed for some tests in this module
    # to work. If it would not register properly and used the same keys as logic above it, after
    # disabling one of effects attr value would revert to its base value
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod2])
    eve_affector_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect1_id, eve_effect2_id],
        defeff_id=eve_effect2_id)
    eve_affectee_item_id = client.mk_eve_ship(
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_affector_item = api_fit.add_module(type_id=eve_affector_item_id, state=consts.ApiModuleState.offline)
    api_affectee_item = api_fit.set_ship(type_id=eve_affectee_item_id)
    # Verification
    api_affectee_item.update()
    assert api_affectee_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_affectee_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_affector_item.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_affectee_item.update()
    assert api_affectee_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_affectee_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_affector_item.change_module(state=consts.ApiModuleState.offline)
    # Verification
    api_affectee_item.update()
    assert api_affectee_item.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_affectee_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(20)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(20)
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_booster_attr_different_effects(client, consts):
    # This case is theoretical. Unlike skills and implants, boosters are likely not part of the
    # brain-in-the-box, and behave the same way as the rest of items: modification is applied only
    # once
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_booster_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 5},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 30},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_booster = api_fit.add_booster(type_id=eve_booster_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(35)
    api_mod = api_module.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_add
    assert api_mod.initial_str == approx(5)
    assert api_mod.applied_str == approx(5)
    assert api_mod.affectors.one().item_id == api_booster.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id
