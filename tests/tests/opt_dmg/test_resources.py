# Items which do not change damage, but give CPU for those which do
from fw import approx
from tests.opt_dmg import (
    make_eve_cpu_item,
    make_eve_dmg_mod,
    make_eve_dmg_rig,
    make_eve_ship,
    setup_opt_dmg_basics,
)


def test_module(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=30)
    eve_cpu_mod_id = make_eve_cpu_item(client=client, basic_info=eve_basic_info, consts=consts, cpu_output=50)
    eve_ship1_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=4, cpu_output=50)
    eve_ship2_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=4, cpu_output=120)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1, eve_cpu_mod_id: 1}, budget=10)
    # Verification - there is CPU for one damage module without the other one
    assert sorted(api_result.type_ids) == sorted([eve_mod_id, eve_mod_id, eve_mod_id, eve_cpu_mod_id])
    assert api_result.price == approx(4)
    assert api_result.dps == approx(159.295065)
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1, eve_cpu_mod_id: 1}, budget=10)
    # Verification - no use of it
    assert api_result.type_ids == [eve_mod_id, eve_mod_id, eve_mod_id, eve_mod_id]
    assert api_result.dps == approx(168.309737)


def test_rig(client, consts):
    # Rigs which give CPU take slots of rigs which give damage
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=30)
    eve_dmg_rig_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_cpu_rig_id = make_eve_cpu_item(
        client=client, basic_info=eve_basic_info, consts=consts, cpu_output=30, is_rig=True)
    eve_ship_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=2, rig_slots=2, cpu_output=30)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1, eve_dmg_rig_id: 1, eve_cpu_rig_id: 1}, budget=10)
    # Verification - 2 rigs which give damage and one module give 139.94649
    assert sorted(api_result.type_ids) == sorted([eve_mod_id, eve_mod_id, eve_dmg_rig_id, eve_cpu_rig_id])
    assert api_result.dps == approx(151.136935)


def test_fit_over_limit(client, consts):
    # What is fitted takes too much CPU, but it can be fixed
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=30)
    eve_cpu_mod_id = make_eve_cpu_item(client=client, basic_info=eve_basic_info, consts=consts, cpu_output=50)
    eve_other_id = client.mk_eve_module(attrs={eve_basic_info.cpu_attr_id: 60})
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, cpu_output=50)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_fit.add_module(type_id=eve_other_id, state=consts.ApiModuleState.online)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1, eve_cpu_mod_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_mod_id, eve_cpu_mod_id])
    assert api_result.dps == approx(121.806)


def test_resource_use(client, consts):
    # Modules can change how much CPU other items take, instead of changing CPU output
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_other_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_use_mult_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_use_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_other_grp_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_use_mult_attr_id,
        affectee_attr_id=eve_basic_info.cpu_attr_id)
    eve_use_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod])
    # Raises CPU use of the other module by 20
    eve_mod1_id = client.mk_eve_module(
        attrs={eve_basic_info.bonus_attr_id: 1.3, eve_basic_info.cpu_attr_id: 20, eve_use_mult_attr_id: 1.2},
        eff_ids=[eve_dmg_effect_id, eve_use_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=20)
    # Halves CPU use of the other module
    eve_mod3_id = client.mk_eve_module(
        attrs={eve_use_mult_attr_id: 0.5}, eff_ids=[eve_use_effect_id], rack=consts.Rack.low)
    eve_other_id = client.mk_eve_module(grp_id=eve_other_grp_id, attrs={eve_basic_info.cpu_attr_id: 100})
    eve_ship1_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3, cpu_output=160)
    eve_ship2_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3, cpu_output=120)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    api_fit.add_module(type_id=eve_other_id, state=consts.ApiModuleState.online)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification - the 1st module leaves CPU for just one of the 2nd ones, they give 154.893706
    assert sorted(api_result.type_ids) == sorted([eve_mod2_id, eve_mod2_id, eve_mod2_id])
    assert api_result.dps == approx(159.295065)
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1, eve_mod3_id: 1}, budget=10)
    # Verification - 100 * 1.2 * 1.2 * 0.5 + 20 * 2 = 112 CPU
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod1_id, eve_mod3_id])
    assert api_result.dps == approx(166.362309)


def test_no_resource_use(client, consts):
    # A module makes other ones take no CPU at all
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_use_mult_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_use_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_use_mult_attr_id,
        affectee_attr_id=eve_basic_info.cpu_attr_id)
    eve_use_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod])
    eve_mod1_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2, eve_basic_info.cpu_attr_id: 20},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_mod2_id = client.mk_eve_module(
        attrs={eve_use_mult_attr_id: 0}, eff_ids=[eve_use_effect_id], rack=consts.Rack.low)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3, cpu_output=10)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    # Verification
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod1_id, eve_mod2_id])
    assert api_result.dps == approx(142.978806)


def test_damage_and_resource_use(client, consts):
    # A module changes damage, and halves CPU use of other modules
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_grp_id = client.mk_eve_item_group(cat_id=consts.EveItemCat.module)
    eve_use_mult_attr_id = client.mk_eve_attr()
    eve_dmg_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_basic_info.bonus_attr_id,
        affectee_attr_id=eve_basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_dmg_effect_id = client.mk_eve_effect(mod_info=[eve_dmg_mod])
    eve_use_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_grp,
        loc=consts.EveModLoc.ship,
        grp=eve_grp_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_use_mult_attr_id,
        affectee_attr_id=eve_basic_info.cpu_attr_id)
    eve_use_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod])
    eve_mod_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_basic_info.bonus_attr_id: 1.2, eve_basic_info.cpu_attr_id: 20},
        eff_ids=[eve_dmg_effect_id],
        rack=consts.Rack.low)
    eve_good_saver_id, eve_bad_saver_id = (
        client.mk_eve_module(
            attrs={eve_basic_info.bonus_attr_id: bonus, eve_use_mult_attr_id: 0.5},
            eff_ids=[eve_dmg_effect_id, eve_use_effect_id],
            rack=consts.Rack.low)
        for bonus in (1.05, 0.95))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3, cpu_output=20)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    for eve_saver_id, dps in ((eve_good_saver_id, 147.05787), (eve_bad_saver_id, 135.829865)):
        for eve_mod_ids in ((eve_mod_id, eve_saver_id), (eve_saver_id, eve_mod_id)):
            # Action
            api_result = api_fit.opt_fit_dmg(candidates_unlimited=dict.fromkeys(eve_mod_ids, 1), budget=10)
            # Verification
            assert sorted(api_result.type_ids) == sorted([eve_mod_id, eve_mod_id, eve_saver_id])
            assert api_result.dps == approx(dps)


def test_rounding(client, consts):
    # Halves of CPU and powergrid are rounded in favor of a fit or against it
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_pg_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_pg_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    # Strong modules take a bit more than weak ones
    eve_mod1_id = make_eve_dmg_mod(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=10.395, attrs={eve_pg_attr_id: 1.005})
    eve_mod2_id = make_eve_dmg_mod(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.15, cpu=10.39, attrs={eve_pg_attr_id: 1})
    eve_ship1_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        low_slots=2,
        cpu_output=20.79,
        attrs={eve_pg_output_attr_id: 100})
    eve_ship2_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        low_slots=2,
        cpu_output=20.785,
        attrs={eve_pg_output_attr_id: 100})
    eve_ship3_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        low_slots=2,
        cpu_output=100,
        attrs={eve_pg_output_attr_id: 2.01})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Verification - it is optimistic by default, 2 strong modules take 20.78 of 20.79
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1}, budget=10)
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.optimistic)
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    # Verification - 2 strong modules take 20.8, with a weak one it is 20.79 of 20.79
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.pessimistic)
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod2_id])
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    # Verification - output is rounded too, 20.78 of 20.79
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.optimistic)
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    # Verification - 20.78 of 20.78
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.pessimistic)
    assert api_result.type_ids == [eve_mod2_id, eve_mod2_id]
    # Action
    api_fit.set_ship(type_id=eve_ship3_id)
    # Verification - 2 of 2.01 powergrid
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.optimistic)
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    # Verification - 2.01 of 2.01 powergrid
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.pessimistic)
    assert sorted(api_result.type_ids) == sorted([eve_mod1_id, eve_mod2_id])


def test_rounding_fitting_items(client, consts):
    # Rounding can decide how many items which give CPU are needed
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, cpu=10.395)
    eve_cpu_rig_id = make_eve_cpu_item(
        client=client, basic_info=eve_basic_info, consts=consts, cpu_output=20, is_rig=True)
    eve_ship_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=5, rig_slots=2, cpu_output=31.98)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Verification - 5 modules take 51.95 of 51.98
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1, eve_cpu_rig_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.optimistic)
    assert sorted(api_result.type_ids) == sorted([eve_mod_id] * 5 + [eve_cpu_rig_id])
    # Verification - 5 modules take 52 of 71.98
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1, eve_cpu_rig_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.pessimistic)
    assert sorted(api_result.type_ids) == sorted([eve_mod_id] * 5 + [eve_cpu_rig_id] * 2)


def test_rounding_fit_over_limit(client, consts):
    # What is fitted takes too much CPU only with pessimistic rounding, but it can be fixed
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_dmg_rig_id = make_eve_dmg_rig(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    eve_cpu_mod_id = make_eve_cpu_item(client=client, basic_info=eve_basic_info, consts=consts, cpu_output=50)
    eve_other_id = client.mk_eve_module(attrs={eve_basic_info.cpu_attr_id: 10.395})
    eve_ship_id = make_eve_ship(
        client=client, basic_info=eve_basic_info, low_slots=1, rig_slots=1, cpu_output=20.78)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    for _ in range(2):
        api_fit.add_module(type_id=eve_other_id, state=consts.ApiModuleState.online)
    # Verification - 20.78 of 20.78
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_dmg_rig_id: 1, eve_cpu_mod_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.optimistic)
    assert api_result.type_ids == [eve_dmg_rig_id]
    # Verification - 20.8 of 20.78, or of 70.78 with the module
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_dmg_rig_id: 1, eve_cpu_mod_id: 1},
        budget=10,
        fitting_rounding=consts.ApiStatRounding.pessimistic)
    assert sorted(api_result.type_ids) == sorted([eve_dmg_rig_id, eve_cpu_mod_id])
