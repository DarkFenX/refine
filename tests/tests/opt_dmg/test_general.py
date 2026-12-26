from fw import Absent, approx, check_no_field
from fw.api import AddMode, FitStatsOptions, StatDmgItemKinds, StatTime
from tests.opt_dmg import make_eve_dmg_mod, make_eve_ship, setup_opt_dmg_basics


def make_eve_dmg_mods(*, client, consts, basic_info, eve_bonus_attr_id, items, cpu=0):
    # Modules which have the same effect, for every group and bonus
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_bonus_attr_id,
        affectee_attr_id=basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    return [
        client.mk_eve_module(
            grp_id=eve_grp_id,
            attrs={eve_bonus_attr_id: bonus, basic_info.cpu_attr_id: cpu},
            eff_ids=[eve_effect_id],
            rack=consts.Rack.low)
        for eve_grp_id, bonus in items]


def make_eve_booster_mod(*, client, consts, eve_bonus_attr_id, eve_grp_id, bonus):
    # Module which does nothing alone, but improves the bonus of modules which belong to a group
    eve_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_attr_id,
        affectee_attr_id=eve_bonus_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    return client.mk_eve_module(attrs={eve_attr_id: bonus}, eff_ids=[eve_effect_id], rack=consts.Rack.low)


def test_best(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 3}, budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod2_id, eve_mod2_id]
    assert api_result.price == approx(6)
    assert api_result.dps == approx(142.978806)


def test_budget(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 3}, budget=4)
    # Verification - 2 of the better module are over budget, the best within it is a mix
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod2_id])
    assert api_result.price == approx(4)
    assert api_result.dps == approx(132.392403)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 3}, budget=0)
    # Verification - nothing fits into the budget
    assert api_result.type_ids == []
    assert api_result.price == approx(0)
    assert api_result.dps == approx(101.505)


def test_stacking_difference(client, consts):
    # Modules which are the same alone, but are penalized separately due to different operators
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod1_id = make_eve_dmg_mod(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.18, op=consts.EveModOp.pre_mul)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification - 2 of the better module give 142.978806
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod2_id])
    assert api_result.price == approx(2)
    assert api_result.dps == approx(143.73108)


def test_candidate_affects_candidate(client, consts):
    # Weaker modules can be better together, if one of them improves the other one
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_grp2_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_boost_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_boost_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp2_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=eve_basic_info.bonus_attr_id)
    eve_boost_effect_id = client.mk_eve_effect(mod_info=[eve_boost_mod])
    eve_mod1_id = client.mk_eve_module(
        grp_id=eve_grp1_id,
        attrs={eve_basic_info.bonus_attr_id: 1.05, eve_boost_attr_id: 1.5},
        eff_ids=[eve_dmg_effect_id, eve_boost_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = client.mk_eve_module(
        grp_id=eve_grp2_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_mod3_id = client.mk_eve_module(
        grp_id=eve_grp1_id,
        attrs={eve_basic_info.bonus_attr_id: 1.25},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1, eve_mod3_id: 1}, budget=10)
    # Verification - 2 of the module which is the best alone give 154.449983
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod2_id])
    assert api_result.dps == approx(190.648802)


def test_candidate_affected_by_rig(client, consts):
    # The module with the lowest bonus is the best one, since the rig improves it
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_grp2_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_boost_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_boost_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp1_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=eve_basic_info.bonus_attr_id)
    eve_boost_effect_id = client.mk_eve_effect(mod_info=[eve_boost_mod])
    eve_rig_id = client.mk_eve_rig(attrs={eve_boost_attr_id: 1.1}, eff_ids=[eve_boost_effect_id])
    eve_mod1_id = client.mk_eve_module(
        grp_id=eve_grp1_id,
        attrs={eve_basic_info.bonus_attr_id: 1.15},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = client.mk_eve_module(
        grp_id=eve_grp2_id,
        attrs={eve_basic_info.bonus_attr_id: 1.22},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_fit.add_rig(type_id=eve_rig_id)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    assert api_result.dps == approx(157.977382)


def test_set_bonus(client, consts):
    # Modules can make each other better via a rig, which is penalized together with them
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_dmg_mult_attr_id = eve_basic_info.dmg_basic_info.dmg_mult_attr_id
    eve_set_bonus_attr_id = client.mk_eve_attr()
    eve_rig_mult_attr_id = client.mk_eve_attr()
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_rig_mult_attr_id,
        affectee_attr_id=eve_dmg_mult_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_rig(attrs={eve_rig_mult_attr_id: 1}, eff_ids=[eve_rig_effect_id])
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_set_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_set_bonus_attr_id,
        affectee_attr_id=eve_rig_mult_attr_id)
    eve_set_effect_id = client.mk_eve_effect(mod_info=[eve_set_mod])
    eve_mod1_id = client.mk_eve_module(
        attrs={eve_basic_info.bonus_attr_id: 1.05, eve_set_bonus_attr_id: 0.15},
        eff_ids=[eve_dmg_effect_id, eve_set_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = client.mk_eve_module(
        attrs={eve_basic_info.bonus_attr_id: 1.2}, eff_ids=[eve_dmg_effect_id], rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification - without the rig, only strength of modules matters
    assert api_result.type_ids == [eve_mod2_id, eve_mod2_id, eve_mod2_id]
    assert api_result.dps == approx(159.295065)
    # Action
    api_fit.add_rig(type_id=eve_rig_id)
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification - 3 of the 1st module give 160.194433
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod1_id, eve_mod2_id])
    assert api_result.dps == approx(161.56661)


def test_flat_bonus(client, consts):
    # Flat bonuses of different strength are not supported by the search, so every set of modules
    # with them is tried. There are too many regular modules to do the same with them
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_flat_effect_id, eve_mult_effect_id = (
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=consts.EveModLoc.ship,
            op=eve_op,
            affector_attr_id=eve_basic_info.bonus_attr_id,
            affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)])
        for eve_op in (consts.EveModOp.mod_add, consts.EveModOp.post_mul))
    eve_flat1_id, eve_flat2_id = (
        client.mk_eve_module(
            attrs={eve_basic_info.bonus_attr_id: bonus}, eff_ids=[eve_flat_effect_id], rack=consts.Rack.low)
        for bonus in (0.3, 0.5))
    eve_best_id, *eve_weak_ids = (
        client.mk_eve_module(
            attrs={eve_basic_info.bonus_attr_id: 1.2 - i / 400}, eff_ids=[eve_mult_effect_id], rack=consts.Rack.low)
        for i in range(40))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=10)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={
            eve_flat1_id: 2.5, eve_flat2_id: 5, eve_best_id: 2, **dict.fromkeys(eve_weak_ids, 2)},
        budget=30)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_flat1_id] * 5 + [eve_flat2_id] * 2 + [eve_best_id] * 3)
    assert api_result.price == approx(28.5)
    assert api_result.dps == approx(557.532727)


def test_same_effects(client, consts):
    # Every module has its own effect, but all of them do the same. If that was not known, there
    # would be too many combinations to try
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_ids = [
        make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2 - i / 400)
        for i in range(20)]
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=dict.fromkeys(eve_mod_ids, 1), budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod_ids[0]] * 6
    assert api_result.dps == approx(172.908618)


def test_many_types(client, consts):
    # There are more types than positions for 2 of each, relations between them still have to be
    # found: one of the last ones improves the other one
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_grp2_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_boost_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_boost_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp2_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_boost_attr_id,
        affectee_attr_id=eve_basic_info.bonus_attr_id)
    eve_boost_effect_id = client.mk_eve_effect(mod_info=[eve_boost_mod])
    eve_other_ids = [
        client.mk_eve_module(
            grp_id=eve_grp1_id,
            attrs={eve_basic_info.bonus_attr_id: 1.2 - i / 10000},
            eff_ids=[eve_dmg_effect_id],
            rack=consts.Rack.low)
        for i in range(600)]
    eve_boosted_id = client.mk_eve_module(
        grp_id=eve_grp2_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_booster_id = client.mk_eve_module(
        grp_id=eve_grp1_id,
        attrs={eve_boost_attr_id: 1.5},
        eff_ids=[eve_boost_effect_id],
        rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited=dict.fromkeys([*eve_other_ids, eve_boosted_id, eve_booster_id], 1), budget=10)
    # Verification - 2 of the best other module give 142.978806
    assert sorted(api_result.type_ids) == sorted([eve_boosted_id, eve_booster_id])
    assert api_result.dps == approx(182.709)


def test_equal_boosters(client, consts):
    # 2 modules do the same, and each of them is improved by its own module in the same way
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_bonus_attr_id = client.mk_eve_attr(stackable=False)
    eve_grp1_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_grp2_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_dmg_mod1_id, eve_dmg_mod2_id = make_eve_dmg_mods(
        client=client,
        consts=consts,
        basic_info=eve_basic_info,
        eve_bonus_attr_id=eve_bonus_attr_id,
        items=[(eve_grp1_id, 1.2), (eve_grp2_id, 1.2)])
    eve_booster1_id = make_eve_booster_mod(
        client=client, consts=consts, eve_bonus_attr_id=eve_bonus_attr_id, eve_grp_id=eve_grp1_id, bonus=1.5)
    eve_booster2_id = make_eve_booster_mod(
        client=client, consts=consts, eve_bonus_attr_id=eve_bonus_attr_id, eve_grp_id=eve_grp2_id, bonus=1.5)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Verification - whichever pair is too expensive, the other one is found
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_dmg_mod1_id: 1, eve_dmg_mod2_id: 1, eve_booster1_id: 1, eve_booster2_id: 10},
        budget=10)
    assert sorted(api_result.type_ids) == sorted([eve_dmg_mod1_id, eve_booster1_id])
    assert api_result.dps == approx(182.709)
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_dmg_mod1_id: 1, eve_dmg_mod2_id: 1, eve_booster1_id: 10, eve_booster2_id: 1},
        budget=10)
    assert sorted(api_result.type_ids) == sorted([eve_dmg_mod2_id, eve_booster2_id])
    assert api_result.dps == approx(182.709)


def test_weak_booster(client, consts):
    # When everything is fitted, stacking penalties hide what the weakest module does
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_bonus_attr_id = client.mk_eve_attr(stackable=False)
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_dmg_mod_id, = make_eve_dmg_mods(
        client=client,
        consts=consts,
        basic_info=eve_basic_info,
        eve_bonus_attr_id=eve_bonus_attr_id,
        items=[(eve_grp_id, 1.2)])
    eve_strong_ids = [
        make_eve_booster_mod(
            client=client, consts=consts, eve_bonus_attr_id=eve_bonus_attr_id, eve_grp_id=eve_grp_id, bonus=2 - i / 20)
        for i in range(9)]
    eve_weak_id = make_eve_booster_mod(
        client=client, consts=consts, eve_bonus_attr_id=eve_bonus_attr_id, eve_grp_id=eve_grp_id, bonus=1.5)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action - strong ones are too expensive to be used with the other module
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_dmg_mod_id: 1, eve_weak_id: 1, **dict.fromkeys(eve_strong_ids, 10)}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_dmg_mod_id, eve_weak_id])
    assert api_result.dps == approx(182.709)


def test_hidden_damage(client, consts):
    # A module does nothing without another one. When everything is fitted, stacking penalties hide
    # that they do something together
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp1_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_grp2_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_strong_ids = []
    for _ in range(5):
        eve_mod_id, = make_eve_dmg_mods(
            client=client,
            consts=consts,
            basic_info=eve_basic_info,
            eve_bonus_attr_id=client.mk_eve_attr(),
            items=[(eve_grp1_id, 1.5)],
            cpu=50)
        eve_strong_ids.append(eve_mod_id)
    eve_bonus_attr_id = client.mk_eve_attr()
    eve_idle_id, = make_eve_dmg_mods(
        client=client,
        consts=consts,
        basic_info=eve_basic_info,
        eve_bonus_attr_id=eve_bonus_attr_id,
        items=[(eve_grp2_id, 1)])
    eve_booster_id = make_eve_booster_mod(
        client=client, consts=consts, eve_bonus_attr_id=eve_bonus_attr_id, eve_grp_id=eve_grp2_id, bonus=1.1)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, cpu_output=10)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited=dict.fromkeys([*eve_strong_ids, eve_idle_id, eve_booster_id], 1), budget=10)
    # Verification - there is not enough of CPU for strong modules
    assert sorted(api_result.type_ids) == sorted([eve_idle_id, eve_booster_id])
    assert api_result.dps == approx(111.6555)


def test_indirect_booster(client, consts):
    # Modules change an attribute of the ship, and the ship changes bonuses of other modules
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_bonus_attr_id = client.mk_eve_attr()
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_dmg_mod_id, = make_eve_dmg_mods(
        client=client,
        consts=consts,
        basic_info=eve_basic_info,
        eve_bonus_attr_id=eve_bonus_attr_id,
        items=[(eve_grp_id, 1.2)])
    eve_ship_attr_id = client.mk_eve_attr()
    eve_ship_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_ship_attr_id,
        affectee_attr_id=eve_bonus_attr_id)
    eve_ship_effect_id = client.mk_eve_effect(mod_info=[eve_ship_mod])
    eve_booster_attr_id = client.mk_eve_attr()
    eve_booster_ids = []
    for eve_op, value in ((consts.EveModOp.post_mul, 1.5), (consts.EveModOp.post_assign, 1)):
        eve_booster_mod = client.mk_eve_effect_mod(
            func=consts.EveModFunc.item,
            loc=consts.EveModLoc.ship,
            op=eve_op,
            affector_attr_id=eve_booster_attr_id,
            affectee_attr_id=eve_ship_attr_id)
        eve_booster_effect_id = client.mk_eve_effect(mod_info=[eve_booster_mod])
        eve_booster_ids.append(client.mk_eve_module(
            attrs={eve_booster_attr_id: value}, eff_ids=[eve_booster_effect_id], rack=consts.Rack.low))
    eve_ship_ids = [
        client.mk_eve_ship(
            attrs={eve_basic_info.low_slots_attr_id: 2, eve_ship_attr_id: value}, eff_ids=[eve_ship_effect_id])
        for value in (1, 0.8)]
    client.create_sources()
    api_sol = client.create_sol()
    # The first ship does nothing without the booster, the second one stops doing it with the booster
    for eve_ship_id, eve_booster_id, dps in (
            (eve_ship_ids[0], eve_booster_ids[0], 182.709),
            (eve_ship_ids[1], eve_booster_ids[1], 121.806)):
        api_fit = api_sol.create_fit()
        api_fit.set_ship(type_id=eve_ship_id)
        eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
        # Action
        api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_dmg_mod_id: 1, eve_booster_id: 1}, budget=10)
        # Verification
        assert sorted(api_result.type_ids) == sorted([eve_dmg_mod_id, eve_booster_id])
        assert api_result.dps == approx(dps)


def test_indirect_pair(client, consts):
    # Items do not change each other, but the ship uses what both of them change
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_dmg_mult_attr_id = eve_basic_info.dmg_basic_info.dmg_mult_attr_id
    eve_ship_attr_id = client.mk_eve_attr()
    eve_ship_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_ship_attr_id,
        affectee_attr_id=eve_dmg_mult_attr_id)
    eve_ship_effect_id = client.mk_eve_effect(mod_info=[eve_ship_mod])
    eve_add_attr_id, eve_mult_attr_id = client.mk_eve_attr(), client.mk_eve_attr()
    eve_add_effect_id, eve_mult_effect_id = (
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.item,
            loc=consts.EveModLoc.ship,
            op=eve_op,
            affector_attr_id=eve_attr_id,
            affectee_attr_id=eve_ship_attr_id)])
        for eve_op, eve_attr_id in (
            (consts.EveModOp.mod_add, eve_add_attr_id), (consts.EveModOp.post_mul, eve_mult_attr_id)))
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    # They add 10 to the attribute, the last one also makes damage lower, and it is not worth it alone
    add_attrs, bad_add_attrs = {eve_add_attr_id: 10}, {eve_add_attr_id: 10, eve_basic_info.bonus_attr_id: 0.9}
    eve_add_mod_id = client.mk_eve_module(attrs=add_attrs, eff_ids=[eve_add_effect_id], rack=consts.Rack.low)
    eve_add_rig_id = client.mk_eve_rig(attrs=add_attrs, eff_ids=[eve_add_effect_id])
    eve_bad_mod_id = client.mk_eve_module(
        attrs=bad_add_attrs, eff_ids=[eve_add_effect_id, eve_dmg_effect_id], rack=consts.Rack.low)
    # They multiply it by 3
    mult_attrs = {eve_mult_attr_id: 3}
    eve_mult_mod_id = client.mk_eve_module(attrs=mult_attrs, eff_ids=[eve_mult_effect_id], rack=consts.Rack.low)
    eve_mult_rig_id = client.mk_eve_rig(attrs=mult_attrs, eff_ids=[eve_mult_effect_id])
    eve_ship_id = client.mk_eve_ship(
        attrs={eve_basic_info.low_slots_attr_id: 2, eve_basic_info.rig_slots_attr_id: 1, eve_ship_attr_id: 0},
        eff_ids=[eve_ship_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    for eve_item_ids, eve_picked_ids, dps in (
            ((eve_add_mod_id, eve_mult_mod_id), (eve_add_mod_id, eve_mult_mod_id), 131.9565),
            ((eve_add_rig_id, eve_mult_mod_id), (eve_add_rig_id, eve_mult_mod_id, eve_mult_mod_id), 192.8595),
            ((eve_add_mod_id, eve_mult_rig_id), (eve_add_mod_id, eve_add_mod_id, eve_mult_rig_id), 162.408),
            ((eve_bad_mod_id, eve_mult_mod_id), (eve_bad_mod_id, eve_mult_mod_id), 118.76085),
            ((eve_bad_mod_id, eve_mult_rig_id), (eve_bad_mod_id, eve_bad_mod_id, eve_mult_rig_id), 133.463517)):
        api_fit = api_sol.create_fit()
        api_fit.set_ship(type_id=eve_ship_id)
        eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
        # Action
        api_result = api_fit.opt_fit_dmg(candidates_unlimited=dict.fromkeys(eve_item_ids, 1), budget=10)
        # Verification
        assert sorted(api_result.type_ids) == sorted(eve_picked_ids)
        assert api_result.dps == approx(dps)


def test_time_reload(client, consts):
    # One module which makes reloads faster adds no whole shot, but two of them do
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_reload_mult_attr_id = client.mk_eve_attr()
    eve_reload_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_reload_mult_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.reload_time_attr_id)
    eve_reload_effect_id = client.mk_eve_effect(mod_info=[eve_reload_mod])
    eve_mod_id = client.mk_eve_module(
        attrs={eve_reload_mult_attr_id: 0.95}, eff_ids=[eve_reload_effect_id], rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action - 100 shots take 100 seconds, then there is a reload, which takes 9.025 seconds with 2 modules
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1}, budget=10, stat_time=StatTime.sim(time=109.1))
    # Verification - 101 shots
    assert api_result.type_ids == [eve_mod_id, eve_mod_id]
    assert api_result.dps == approx(93.968882)


def test_price_tiebreaker(client, consts):
    # On equal DPS, the cheaper combination wins
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 5, eve_mod2_id: 2}, budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod2_id]
    assert api_result.price == approx(2)
    assert api_result.dps == approx(121.806)


def test_free_slots(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_other_id = client.mk_eve_module(rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_other1 = api_fit.add_module(type_id=eve_other_id, rack=consts.Rack.low, add_mode=AddMode.replace(pos=1))
    api_other2 = api_fit.add_module(type_id=eve_other_id, rack=consts.Rack.low, add_mode=AddMode.replace(pos=5))
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10)
    # Verification - module in the middle takes a slot, gaps around it are free, module past the
    # last slot takes none
    assert api_result.type_ids == [eve_mod_id, eve_mod_id]
    assert api_result.dps == approx(142.978806)
    # Fit is left as it was
    api_fit.update()
    assert len(api_fit.modules.low) == 6
    assert api_fit.modules.low.map(lambda i: i.id) == [None, api_other1.id, None, None, None, api_other2.id]


def test_fit_change(client, consts):
    # Nothing is left from stats which were requested before the fit has changed
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_turret = eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(203.01), 0, 0, 0]
    # Action
    api_turret.remove()
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod_id]
    assert api_result.dps == approx(121.806)


def test_no_ship(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10)
    # Verification - no ship, no low slots
    assert api_result.type_ids == []
    assert api_result.price == approx(0)
    assert api_result.dps == approx(101.505)


def test_prefilter(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_mod_mid_id = make_eve_dmg_mod(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=2, rack=consts.Rack.mid)
    eve_mod_expensive_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=2)
    eve_mod_useless_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1)
    eve_rig_id = client.mk_eve_rig()
    eve_unknown_id = client.alloc_item_id()
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={
            eve_mod_id: 1,
            eve_mod_mid_id: 1,
            eve_mod_expensive_id: 11,
            eve_mod_useless_id: 0,
            eve_rig_id: 0,
            eve_unknown_id: 0},
        budget=10)
    # Verification - mid slot modules, rigs which do nothing, unknown items and items over budget are
    # not used
    assert api_result.type_ids == [eve_mod_id]
    assert api_result.price == approx(1)
    assert api_result.dps == approx(111.6555)


def test_item_kinds(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        budget=10,
        stat_item_kinds=StatDmgItemKinds(default=False, missile=True))
    # Verification - turret damage is not counted, so the module adds nothing
    assert api_result.type_ids == []
    assert api_result.dps == approx(0)


def test_time(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10, stat_time=StatTime.sim())
    # Verification - 100 shots in 100 seconds, then 10 seconds of reload
    assert api_result.type_ids == [eve_mod_id]
    assert api_result.dps == approx(110.732727)


def test_crits(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1}, budget=10, stat_crits=consts.ApiStatCrits.exclude)
    # Verification
    assert api_result.type_ids == [eve_mod_id, eve_mod_id]
    assert api_result.dps == approx(140.85888)


def test_parallel(client, consts):
    # Enough combinations to use several threads; both budget and CPU decide the result
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    mod_specs = [(1.02, 1, 10), (1.05, 2, 15), (1.07, 3, 20), (1.1, 5, 25), (1.12, 6, 30),
                 (1.15, 8, 35), (1.17, 9, 40), (1.2, 12, 45), (1.25, 16, 50)]
    eve_mod_ids = [
        make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=bonus, cpu=cpu)
        for bonus, _, cpu in mod_specs]
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=7, cpu_output=110)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Limit can be lower or higher than count of threads in the pool
    for thread_limit in (Absent, 1, 2, 100):
        # Action
        api_result = api_fit.opt_fit_dmg(
            candidates_unlimited={
                eve_mod_id: spec[1] for eve_mod_id, spec in zip(eve_mod_ids, mod_specs, strict=True)},
            budget=30,
            thread_limit=thread_limit)
        # Verification
        assert sorted(api_result.type_ids) == sorted([eve_mod_ids[1], eve_mod_ids[7], eve_mod_ids[8]])
        assert api_result.price == approx(30)
        assert api_result.dps == approx(153.185282)
    # Fit is left as it was
    api_fit.update()
    with check_no_field():
        api_fit.modules.low  # ruff:ignore[useless-expression]


def test_validation(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=40)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.3, cpu=70)
    eve_mod3_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=2, cpu=110)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, cpu_output=100)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1, eve_mod3_id: 1},
        budget=10)
    # Verification - third module fails alone, any pair with the second one fails too
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    assert api_result.dps == approx(142.978806)
