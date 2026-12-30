from fw import approx


def test_same_item_attr_different_effects(client, consts):
    # Tested on Tranquility on 2026-12-30 in space, EY-1005 implant increases virus coherence of
    # dual-action analyzers (with two different skill requirements) like Zeugma 2 times via
    # different effects (130 + 5 + 5 = 140). The very same scenario, but with modifications coming
    # from e.g. a rig, gets those deduplicated.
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
    eve_skill1_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect1_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect2_id])
    eve_implant_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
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
    api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_fit.add_skill(type_id=eve_skill2_id, level=5)
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(140)
    assert len(api_module.mods[eve_affectee_attr_id]) == 4
    api_mods = [
        m for m in api_module.mods[eve_affectee_attr_id]
        if m.affectors.one().item_id == api_implant.id]
    assert len(api_mods) == 2
    for api_mod in api_mods:
        assert api_mod.op == consts.ApiModOp.mod_add
        assert api_mod.initial_str == approx(5)
        assert api_mod.applied_str == approx(5)
        assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_implant.change_implant(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(135)
    # Action
    api_implant.remove()
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(130)


def test_same_item_attr_different_effects_alone(client, consts):
    # Tested on Tranquility on 2026-12-30 in space, EY-1005 implant increases access difficulty
    # bonus of dual-action analyzers (with two different skill requirements) like Zeugma via
    # different effects as well, but just once: 7 * 5 * 5 * 1.05 = 183.75. The difference to virus
    # coherence is that skills use another operator here. EVE combines skill and implant
    # modifications which do the same thing, and if two combinations consist of the same skills and
    # implants, only one is applied. Adding HC-905 to one of combinations makes EY-1005 apply twice:
    # 7 * 5 * 5 * 1.05 ^ 3 = 202.584375
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_skill_attr_id = client.mk_eve_attr()
    eve_implant_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_skill_effect1_id, eve_skill_effect2_id, eve_implant_effect1_id, eve_implant_effect2_id = (
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc_srq,
            loc=consts.EveModLoc.ship,
            srq=eve_srq_id,
            op=eve_op,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_affectee_attr_id)])
        for eve_op, eve_affector_attr_id in (
            (consts.EveModOp.pre_mul, eve_skill_attr_id),
            (consts.EveModOp.post_percent, eve_implant_attr_id))
        for eve_srq_id in (eve_srq1_id, eve_srq2_id))
    eve_skill1_id = client.mk_eve_skill(attrs={eve_skill_attr_id: 5}, eff_ids=[eve_skill_effect1_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_skill_attr_id: 5}, eff_ids=[eve_skill_effect2_id])
    eve_implant1_id = client.mk_eve_item(
        attrs={eve_implant_attr_id: 5},
        eff_ids=[eve_implant_effect1_id, eve_implant_effect2_id])
    eve_implant2_id = client.mk_eve_item(attrs={eve_implant_attr_id: 5}, eff_ids=[eve_implant_effect1_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 7},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_fit.add_skill(type_id=eve_skill2_id, level=5)
    api_implant1 = api_fit.add_implant(type_id=eve_implant1_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(183.75)
    assert len(api_module.mods[eve_affectee_attr_id]) == 3
    api_mod = api_module.mods[eve_affectee_attr_id].find_by_affector_item(affector_item_id=api_implant1.id).one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(5)
    assert api_mod.applied_str == approx(5)
    # Action
    api_implant2 = api_fit.add_implant(type_id=eve_implant2_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(202.584375)
    assert len(api_module.mods[eve_affectee_attr_id]) == 5
    # Action
    api_implant2.remove()
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(183.75)
    assert len(api_module.mods[eve_affectee_attr_id]) == 3
    # Action - the other combination is not affected
    api_implant1.change_implant(effect_modes={eve_implant_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(183.75)
    assert len(api_module.mods[eve_affectee_attr_id]) == 3


def test_multiple_items_attr_different_effects_alone(client, consts):
    # This case is theoretical. Combinations which consist of the same implants are identical
    # regardless of the order implants got there, even though float errors depend on the order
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
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_implant1_id = client.mk_eve_implant(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_implant2_id = client.mk_eve_implant(
        attrs={eve_affector_attr_id: 15},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_implant3_id = client.mk_eve_implant(
        attrs={eve_affector_attr_id: 10},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # The lib does not define order of implants, so try different ones
    for _ in range(20):
        # Action
        api_implant1 = api_fit.add_implant(type_id=eve_implant1_id)
        api_implant2 = api_fit.add_implant(type_id=eve_implant2_id)
        api_implant3 = api_fit.add_implant(type_id=eve_implant3_id)
        # Verification - 100 * 1.2 * 1.15 * 1.1
        api_module.update()
        assert api_module.attrs[eve_affectee_attr_id].modified == approx(151.8)
        assert len(api_module.mods[eve_affectee_attr_id]) == 3
        # Action
        api_implant1.remove()
        api_implant2.remove()
        api_implant3.remove()


def test_same_item_different_effects_attrs_alone(client, consts):
    # This case is theoretical. EVE identifies combinations of skill and implant modifications by
    # what they consist of and their total strength, so different strengths likely make them
    # different
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr1_id = client.mk_eve_attr()
    eve_affector_attr2_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_effect_ids = [
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc_srq,
            loc=consts.EveModLoc.ship,
            srq=eve_srq_id,
            op=consts.EveModOp.post_percent,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_affectee_attr_id)])
        for eve_srq_id, eve_affector_attr_id in (
            (eve_srq1_id, eve_affector_attr1_id),
            (eve_srq2_id, eve_affector_attr2_id))]
    eve_implant_id = client.mk_eve_item(
        attrs={eve_affector_attr1_id: 20, eve_affector_attr2_id: 50},
        eff_ids=eve_effect_ids)
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_implant(type_id=eve_implant_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(180)
    assert len(api_module.mods[eve_affectee_attr_id]) == 2


def test_combinations(client, consts):
    # Tested on Tranquility on 2026-12-29 and 30: Zeugma Integrated Analyzer, which requires both
    # Hacking and Archaeology, on Heron and Helios, with both skills at 5. EY-1005 implant affects
    # items which require any of the two skills, HC-905 implant - just ones which require Hacking.
    # EVE combines skills and implants which do the same thing, and applies those combinations. In
    # game, tooltip of an attribute shows how many times an implant is applied.
    #
    # Attributes are made up, but values are the same as in game:
    # - 1 is virus coherence, 30 + (50 + 5) + (50 + 5) = 140. EY-1005 is combined with each of the
    #   skills, and is applied twice. HC-905 joins the first combination, which makes it 145;
    # - 2 is access difficulty bonus, 7 * 5 * 5 * 1.05 = 183.75. Skills use another operator, both
    #   combinations consist just of EY-1005, and only one of identical combinations is applied.
    #   HC-905 makes them different: 7 * 5 * 5 * (1.05 * 1.05) * 1.05 = 202.584375;
    # - 3 is virus strength, 30 + 5 = 35 on Heron and 30 + 10 = 40 on Helios. Ship bonus reaches the
    #   analyzer via both skill requirements too, but ships are not combined with anything, and the
    #   bonus is applied once.
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_add_attr_id = client.mk_eve_attr()
    eve_affector_mul_attr_id = client.mk_eve_attr()
    eve_affector_perc_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_affectee_attr3_id = client.mk_eve_attr()
    eve_add_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_add_attr_id,
        affectee_attr_id=eve_affectee_attr1_id)
    eve_add_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_add_attr_id,
        affectee_attr_id=eve_affectee_attr1_id)
    eve_mul_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_affector_mul_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_mul_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_affector_mul_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_perc_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_perc_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_perc_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_perc_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_ship_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_add_attr_id,
        affectee_attr_id=eve_affectee_attr3_id)
    eve_ship_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_add_attr_id,
        affectee_attr_id=eve_affectee_attr3_id)
    eve_add_effect1_id = client.mk_eve_effect(mod_info=[eve_add_mod1])
    eve_add_effect2_id = client.mk_eve_effect(mod_info=[eve_add_mod2])
    eve_mul_effect1_id = client.mk_eve_effect(mod_info=[eve_mul_mod1])
    eve_mul_effect2_id = client.mk_eve_effect(mod_info=[eve_mul_mod2])
    eve_perc_effect1_id = client.mk_eve_effect(mod_info=[eve_perc_mod1])
    eve_perc_effect2_id = client.mk_eve_effect(mod_info=[eve_perc_mod2])
    eve_ship_effect_id = client.mk_eve_effect(mod_info=[eve_ship_mod1, eve_ship_mod2])
    eve_skill1_id = client.mk_eve_skill(
        attrs={eve_affector_add_attr_id: 50, eve_affector_mul_attr_id: 5},
        eff_ids=[eve_add_effect1_id, eve_mul_effect1_id])
    eve_skill2_id = client.mk_eve_skill(
        attrs={eve_affector_add_attr_id: 50, eve_affector_mul_attr_id: 5},
        eff_ids=[eve_add_effect2_id, eve_mul_effect2_id])
    eve_implant1_id = client.mk_eve_item(
        attrs={eve_affector_add_attr_id: 5, eve_affector_perc_attr_id: 5},
        eff_ids=[eve_add_effect1_id, eve_add_effect2_id, eve_perc_effect1_id, eve_perc_effect2_id])
    eve_implant2_id = client.mk_eve_item(
        attrs={eve_affector_add_attr_id: 5, eve_affector_perc_attr_id: 5},
        eff_ids=[eve_add_effect1_id, eve_perc_effect1_id])
    eve_ship1_id = client.mk_eve_ship(attrs={eve_affector_add_attr_id: 5}, eff_ids=[eve_ship_effect_id])
    eve_ship2_id = client.mk_eve_ship(attrs={eve_affector_add_attr_id: 10}, eff_ids=[eve_ship_effect_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr1_id: 30, eve_affectee_attr2_id: 7, eve_affectee_attr3_id: 30},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    api_skill1 = api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=5)
    api_implant1 = api_fit.add_implant(type_id=eve_implant1_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr1_id].modified == approx(140)
    api_mods = api_module.mods[eve_affectee_attr1_id]
    assert len(api_mods) == 4
    assert api_mods.find_by_affector_item(affector_item_id=api_skill1.id).one().applied_str == approx(50)
    assert api_mods.find_by_affector_item(affector_item_id=api_skill2.id).one().applied_str == approx(50)
    api_implant1_mods = api_mods.find_by_affector_item(affector_item_id=api_implant1.id)
    assert [m.applied_str for m in api_implant1_mods] == [approx(5), approx(5)]
    assert api_module.attrs[eve_affectee_attr2_id].modified == approx(183.75)
    api_mods = api_module.mods[eve_affectee_attr2_id]
    assert len(api_mods) == 3
    assert api_mods.find_by_affector_item(affector_item_id=api_skill1.id).one().applied_str == approx(5)
    assert api_mods.find_by_affector_item(affector_item_id=api_skill2.id).one().applied_str == approx(5)
    assert api_mods.find_by_affector_item(affector_item_id=api_implant1.id).one().applied_str == approx(5)
    assert api_module.attrs[eve_affectee_attr3_id].modified == approx(35)
    api_mod = api_module.mods[eve_affectee_attr3_id].one()
    assert api_mod.applied_str == approx(5)
    assert api_mod.affectors.one().item_id == api_ship.id
    # Action
    api_implant2 = api_fit.add_implant(type_id=eve_implant2_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr1_id].modified == approx(145)
    api_mods = api_module.mods[eve_affectee_attr1_id]
    assert len(api_mods) == 5
    api_implant1_mods = api_mods.find_by_affector_item(affector_item_id=api_implant1.id)
    assert [m.applied_str for m in api_implant1_mods] == [approx(5), approx(5)]
    assert api_mods.find_by_affector_item(affector_item_id=api_implant2.id).one().applied_str == approx(5)
    assert api_module.attrs[eve_affectee_attr2_id].modified == approx(202.584375)
    api_mods = api_module.mods[eve_affectee_attr2_id]
    assert len(api_mods) == 5
    api_implant1_mods = api_mods.find_by_affector_item(affector_item_id=api_implant1.id)
    assert [m.applied_str for m in api_implant1_mods] == [approx(5), approx(5)]
    assert api_mods.find_by_affector_item(affector_item_id=api_implant2.id).one().applied_str == approx(5)
    # Action
    api_ship.change_ship(type_id=eve_ship2_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr3_id].modified == approx(40)
    assert api_module.mods[eve_affectee_attr3_id].one().applied_str == approx(10)
