from fw import approx, check_no_field
from tests.opt_dmg import make_eve_dmg_mod, make_eve_dmg_rig, make_eve_ship, setup_opt_dmg_basics


def test_best(client, consts):
    # Rigs and modules share the budget, and are penalized together
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_rig1_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_rig2_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.15)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1, rig_slots=2)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    candidates = {eve_rig1_id: 1, eve_rig2_id: 4, eve_mod1_id: 1, eve_mod2_id: 4}
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=100)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig2_id, eve_rig2_id, eve_mod2_id])
    assert api_result.price == approx(12)
    assert api_result.dps == approx(149.469767)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=6)
    # Verification - 2 of the better rig are over budget with any module
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_rig1_id, eve_mod2_id])
    assert api_result.price == approx(6)
    assert api_result.dps == approx(139.94649)
    # Fit is left as it was
    api_fit.update()
    with check_no_field():
        api_fit.rigs  # ruff:ignore[useless-expression]


def test_free_space(client, consts):
    # Fitted rigs take slots and calibration
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_rig1_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1, calibration=50)
    eve_rig2_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, calibration=150)
    eve_other_id = client.mk_eve_rig(attrs={eve_basic_info.calibration_use_attr_id: 100})
    eve_ship_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=0, rig_slots=3, calibration=300)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_rig1_id: 1, eve_rig2_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig2_id, eve_rig2_id])
    assert api_result.dps == approx(142.978806)
    # Action
    api_fit.add_rig(type_id=eve_other_id)
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_rig1_id: 1, eve_rig2_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_rig2_id])
    assert api_result.dps == approx(132.392403)


def test_drawback(client, consts):
    # The best rig takes away CPU which modules need
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_rig1_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_rig2_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.15, cpu_mult=0.9)
    eve_mod1_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1, cpu=40)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.3, cpu=50)
    eve_ship1_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=2, rig_slots=1, cpu_output=100)
    eve_ship2_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=2, rig_slots=1, cpu_output=120)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    candidates = {eve_rig1_id: 1, eve_rig2_id: 1, eve_mod1_id: 1, eve_mod2_id: 1}
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=10)
    # Verification - with 90 CPU, only one of the better modules fits
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_mod2_id, eve_mod2_id])
    assert api_result.dps == approx(175.854662)
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig2_id, eve_mod2_id, eve_mod2_id])
    assert api_result.dps == approx(180.600839)


def test_limits(client, consts):
    # Rigs which can't be fitted are not used, however good they are
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_rig_size_attr_id = client.mk_eve_attr(id_=consts.EveAttr.rig_size)
    eve_max_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_fitted)
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig1_id = client.mk_eve_rig(
        attrs={eve_basic_info.bonus_attr_id: 1.1, eve_rig_size_attr_id: 2}, eff_ids=[eve_effect_id])
    eve_rig2_id = client.mk_eve_rig(
        grp_id=eve_grp_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2, eve_rig_size_attr_id: 2, eve_max_group_attr_id: 1},
        eff_ids=[eve_effect_id])
    eve_rig3_id = client.mk_eve_rig(
        attrs={eve_basic_info.bonus_attr_id: 1.5, eve_rig_size_attr_id: 3}, eff_ids=[eve_effect_id])
    eve_ship_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=0, rig_slots=3, attrs={eve_rig_size_attr_id: 2})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_rig1_id: 1, eve_rig2_id: 1, eve_rig3_id: 1}, budget=10)
    # Verification - just one of the 2nd rig, and the 3rd one has a wrong size
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_rig1_id, eve_rig2_id])
    assert api_result.dps == approx(139.94649)


def test_set_bonus(client, consts):
    # The rig is worth it only with modules which make it better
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
    eve_set_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_set_bonus_attr_id,
        affectee_attr_id=eve_rig_mult_attr_id)
    eve_set_effect_id = client.mk_eve_effect(mod_info=[eve_set_mod])
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_rig1_id = client.mk_eve_rig(attrs={eve_rig_mult_attr_id: 1}, eff_ids=[eve_rig_effect_id])
    eve_rig2_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_mod1_id = client.mk_eve_module(
        attrs={eve_basic_info.bonus_attr_id: 1.18, eve_set_bonus_attr_id: 0.1},
        eff_ids=[eve_dmg_effect_id, eve_set_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = client.mk_eve_module(
        attrs={eve_basic_info.bonus_attr_id: 1.2}, eff_ids=[eve_dmg_effect_id], rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, rig_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_rig1_id: 1, eve_rig2_id: 1, eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification - the 2nd rig with 2 of the 2nd module gives 151.136935
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_mod1_id, eve_mod1_id])
    assert api_result.dps == approx(155.328703)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_rig1_id: 1, eve_rig2_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig2_id, eve_mod2_id, eve_mod2_id])
    assert api_result.dps == approx(151.136935)


def test_group_limit_change(client, consts):
    # The rig only raises the limit on count of the best modules
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_max_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_fitted)
    eve_limit_bonus_attr_id = client.mk_eve_attr()
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_limit_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_limit_bonus_attr_id,
        affectee_attr_id=eve_max_group_attr_id)
    eve_limit_effect_id = client.mk_eve_effect(mod_info=[eve_limit_mod])
    eve_rig1_id = client.mk_eve_rig(attrs={eve_limit_bonus_attr_id: 1}, eff_ids=[eve_limit_effect_id])
    eve_rig2_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.01)
    eve_mod1_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2, eve_max_group_attr_id: 1},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.05)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, rig_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    candidates = {eve_rig1_id: 1, eve_rig2_id: 1, eve_mod1_id: 1, eve_mod2_id: 1}
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=10)
    # Verification - the 2nd rig allows just one of the 1st module
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_mod1_id, eve_mod1_id])
    assert api_result.dps == approx(142.978806)
    # Action - the limit is reached before anything is added
    api_fit.add_module(type_id=eve_mod1_id, rack=consts.Rack.low, state=consts.ApiModuleState.online)
    api_result = api_fit.opt_fit_dmg(candidates_unlimited=candidates, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig1_id, eve_mod1_id])
    assert api_result.dps == approx(142.978806)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_rig2_id: 1, eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_rig2_id, eve_mod2_id])
