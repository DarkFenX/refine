"""
At some point I realized that I have to replicate EVE's brain-in-the-box behavior (mainly from
zeugma analyzer + EY-1005 interactions, and CPU/powergrid rounding issues). There are more things
going into it than just BitB - it's also the way EVE does PostPercent modification (as one of FC
devs told at some point), and how they are accumulated.

This file contains tests which verify those edge-cases, where order of operations and how EVE
applies them are important.
"""


def test_operators(client, consts):
    # Tested on Tranquility on 2026-12-28, on a Moa (850 pg) with the pg skill 5:
    # - Reactor Control Unit II, +15% as post-multiplication: 1221.87
    # - Medium Ancillary Current Router II, +15% as post-percent: 1221.88
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_post_mul_effect_id, eve_post_perc_effect_id = (
        client.mk_eve_effect(mod_info=[client.mk_eve_effect_mod(
            func=consts.EveModFunc.item,
            loc=consts.EveModLoc.ship,
            op=eve_op,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_affectee_attr_id)])
        for eve_op in (consts.EveModOp.post_mul, consts.EveModOp.post_percent))
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_post_perc_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affector_attr_id: 1.15}, eff_ids=[eve_post_mul_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 15}, eff_ids=[eve_post_perc_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 850})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.add_skill(type_id=eve_skill_id, level=5)
    api_ship1 = api_fit1.set_ship(type_id=eve_ship_id)
    api_fit1.add_module(type_id=eve_module_id)
    api_fit2 = api_sol.create_fit()
    api_fit2.add_skill(type_id=eve_skill_id, level=5)
    api_ship2 = api_fit2.set_ship(type_id=eve_ship_id)
    api_fit2.add_rig(type_id=eve_rig_id)
    # Verification
    assert round(api_ship1.update().attrs[eve_affectee_attr_id].modified, 2) == 1221.87
    assert round(api_ship2.update().attrs[eve_affectee_attr_id].modified, 2) == 1221.88


def test_percent(client, consts):
    # Tested on Tranquility on 2026-12-28: 250mm Railgun I (38 CPU) with the WU skill 5 and t2 algid
    # rig uses 24.23 CPU. When percentage is converted into a multiplier first, it is 24.22
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: -25}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: -15}, eff_ids=[eve_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 38})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_rig(type_id=eve_rig_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    assert round(api_module.update().attrs[eve_affectee_attr_id].modified, 2) == 24.23


def test_brain(client, consts):
    # Tested on Tranquility on 2026-12-29: Celestis (575 powergrid) with the PG skill 5 and a EG-602
    # has 733.12 powergrid, not 733.13. Skills and implants are combined before they are applied to
    # the ship; when they are applied one by one, the value is exactly 733.125, and EVE would round
    # it up due to how python2 handles rounding (half-away-from-0).
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id])
    eve_implant_id = client.mk_eve_implant(attrs={eve_affector_attr_id: 2}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 575})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_implant(type_id=eve_implant_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert 733.12 < api_ship.update().attrs[eve_affectee_attr_id].modified < 733.125


def test_stacking_penalty(client, consts):
    # Tested on Tranquility on 2026-12-29: Caracal (230 m/s) with Navigation 5 and t2 polycarbon
    # flies at 306.47 m/s. Penalized modifications seem to go last even if there is nothing to
    # penalize.
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=False)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 6.6}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 230})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_rig(type_id=eve_rig_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert round(api_ship.update().attrs[eve_affectee_attr_id].modified, 2) == 306.47


def test_stacking_penalty_multiple(client, consts):
    # Tested on Tranquility on 2026-12-29: Condor (30 km targeting range) with the LRT skill 5,
    # 'Repose' core compensation (-46%) and sensor booster (+30%) has 26.33 km targeting range.
    # Exact value is 26.325 km. Penalized modifications are multiplied together first, and value is
    # multiplied by the result. If they were applied one by one, it would be 26.32
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=False)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id])
    eve_module1_id = client.mk_eve_item(attrs={eve_affector_attr_id: -46}, eff_ids=[eve_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_affector_attr_id: 30}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 30000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_module(type_id=eve_module1_id)
    api_fit.add_module(type_id=eve_module2_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert 26325 < api_ship.update().attrs[eve_affectee_attr_id].modified < 26325.001
