import itertools
import math

from fw import approx, check_no_field
from fw.api import AddMode, FitStatsOptions, StatDmgItemKinds, StatsOptionFitDmg, StatTime, ValOptions
from tests.opt_dmg import make_eve_dmg_mod, make_eve_ship, setup_opt_dmg_basics
from tests.stats.dmg import make_eve_ship as make_eve_dmg_ship
from tests.stats.dmg import make_eve_turret_proj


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
    assert api_result.dps == approx(146.1672)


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
    assert api_result.dps == approx(133.9866)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 3}, budget=0)
    # Verification - nothing fits into the budget
    assert api_result.type_ids == []
    assert api_result.price == approx(0)
    assert api_result.dps == approx(101.505)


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


def test_slot_limit(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10, slot_limit=1)
    # Verification
    assert api_result.type_ids == [eve_mod_id]
    assert api_result.dps == approx(121.806)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10, slot_limit=5)
    # Verification - limit above free slot count does not add slots
    assert api_result.type_ids == [eve_mod_id, eve_mod_id, eve_mod_id]
    assert api_result.dps == approx(175.40064)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod_id: 1}, budget=10, slot_limit=0)
    # Verification
    assert api_result.type_ids == []
    assert api_result.dps == approx(101.505)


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
    assert api_result.dps == approx(146.1672)
    # Fit is left as it was
    api_fit.update()
    assert len(api_fit.modules.low) == 6
    assert api_fit.modules.low.map(lambda i: i.id) == [None, api_other1.id, None, None, None, api_other2.id]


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
    # Verification - mid slot modules, items of other kinds, unknown items and items over budget
    # are not tried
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
    assert api_result.dps == approx(144)


def test_parallel(client, consts):
    # Enough combinations to be split into chunks; result is checked against brute force
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    mod_specs = [(1.02, 1, 10), (1.05, 2, 15), (1.07, 3, 20), (1.1, 5, 25), (1.12, 6, 30),
                 (1.15, 8, 35), (1.17, 9, 40), (1.2, 12, 45), (1.25, 16, 50)]
    eve_mod_ids = [
        make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=bonus, cpu=cpu)
        for bonus, _, cpu in mod_specs]
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=7, cpu_output=200)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    budget = 40
    best = (101.505, 0, ())
    for slot_count in range(8):
        for combo in itertools.combinations_with_replacement(range(len(mod_specs)), slot_count):
            price = sum(mod_specs[i][1] for i in combo)
            cpu = sum(mod_specs[i][2] for i in combo)
            if price > budget or cpu > 200:
                continue
            dps = 101.505 * math.prod(mod_specs[i][0] for i in combo)
            if dps > best[0] or (dps == best[0] and price < best[1]):
                best = (dps, price, combo)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: spec[1] for eve_mod_id, spec in zip(eve_mod_ids, mod_specs, strict=True)},
        budget=budget,
        val_options=ValOptions(cpu=True))
    # Verification
    assert sorted(api_result.type_ids) == sorted(eve_mod_ids[i] for i in best[2])
    assert api_result.price == approx(best[1])
    assert api_result.dps == approx(best[0])
    # Fit is left as it was
    api_fit.update()
    with check_no_field():
        api_fit.modules.low  # ruff:ignore[useless-expression]


def test_projectee(client, consts):
    # Applied DPS is the same as the fit's applied DPS stat with the winners fitted
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_turret_id = make_eve_turret_proj(
        client=client, basic_info=eve_basic_info.dmg_basic_info, dmg_mult=1, capacity=1, cycle_time=1000,
        reload_time=10000, range_optimal=3000, range_falloff=43000, tracking=4.05, sig_resolution=40000)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    eve_tgt_ship_id = make_eve_dmg_ship(
        client=client, basic_info=eve_basic_info.dmg_basic_info, radius=123, sig_radius=316)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id, coordinates=(0, 0, 0), movement=(0, 0, 0))
    api_turret = api_fit.add_module(
        type_id=eve_turret_id, state=consts.ApiModuleState.active, charge_type_id=eve_basic_info.charge_id)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_tgt_ship_id, coordinates=(0, 20000, 0), movement=(0, 0, 0))
    api_turret.change_module(add_proj_item_ids=[api_tgt_ship.id])
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1}, budget=10, stat_projectee_item_id=api_tgt_ship.id)
    # Verification
    assert api_result.type_ids == [eve_mod_id]
    api_fit.add_module(type_id=eve_mod_id, rack=consts.Rack.low, state=consts.ApiModuleState.online)
    api_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(),
        StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id)]))
    api_raw_stats, api_applied_stats = api_stats.dmg
    api_raw_dps = api_raw_stats.dps
    api_applied_dps = api_applied_stats.dps
    applied_dps = api_applied_dps.em + api_applied_dps.thermal + api_applied_dps.kinetic + api_applied_dps.explosive
    assert applied_dps < api_raw_dps.em + api_raw_dps.thermal + api_raw_dps.kinetic + api_raw_dps.explosive
    assert api_result.dps == approx(applied_dps)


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
        budget=10,
        val_options=ValOptions(cpu=True))
    # Verification - third module fails alone, any pair with the second one fails too
    assert api_result.type_ids == [eve_mod1_id, eve_mod1_id]
    assert api_result.dps == approx(146.1672)
    # Action
    api_result = api_fit.opt_fit_dmg(candidates_unlimited={eve_mod1_id: 1, eve_mod2_id: 1, eve_mod3_id: 1}, budget=10)
    # Verification - validation is not enabled
    assert api_result.type_ids == [eve_mod3_id, eve_mod3_id]
    assert api_result.dps == approx(406.02)
