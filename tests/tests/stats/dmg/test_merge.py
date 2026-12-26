"""
Internally, damage stats of fits and fleets process equal items (same type, state, charge, etc) just
once, and multiply the result by their count.

Tests in this module cannot check that merging actually happens (it just saves performance), but
they check that items which look the same and deal different damage are not merged.
"""

from fw import Spool, approx
from fw.api import (
    FitStatsOptions,
    FleetStatsOptions,
    ItemStatsOptions,
    StatsOptionFitDmg,
    StatsOptionItemDmg,
    StatTime,
)
from tests.stats.dmg import (
    make_eve_bomb,
    make_eve_charge_normal,
    make_eve_drone,
    make_eve_fighter_assault,
    make_eve_fighter_lr,
    make_eve_ship,
    make_eve_turret_proj,
    make_eve_turret_spool,
    setup_dmg_basics,
)


def test_spool(client, consts):
    # One of turrets has its own spool setting
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_module_id = make_eve_turret_spool(
        client=client, basic_info=eve_basic_info,
        dmg_mult=4.28, spool_step=0.07, spool_max=2.125,
        capacity=5, cycle_time=2180, reload_time=0.01)
    eve_charge_id = make_eve_charge_normal(client=client, basic_info=eve_basic_info, dmgs=(0, 63, 0, 33), volume=0.01)
    client.create_sources()
    api_sol = client.create_sol(default_spool=Spool.spool_scale_to_api(val=1))
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    api_module2 = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    api_module3 = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, approx(1177.027302), 0, approx(616.538111)]
    # Action
    api_module2.change_module(spool_override=Spool.spool_scale_to_api(val=0))
    # Verification
    api_module1_dmg_stats = api_module1.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_module1_dmg_stats.dps == [0, approx(392.342434), 0, approx(205.512704)]
    api_module2_dmg_stats = api_module2.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_module2_dmg_stats.dps == [0, approx(125.549579), 0, approx(65.764065)]
    api_module3_dmg_stats = api_module3.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_module3_dmg_stats.dps == [0, approx(392.342434), 0, approx(205.512704)]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, approx(910.234447), 0, approx(476.789472)]
    # Action
    api_module2.change_module(spool_override=None)
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, approx(1177.027302), 0, approx(616.538111)]


def test_rearm(client, consts):
    # One of fighters is not rearmed, so its ability with limited charges is not used
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sec_charge_count=12, sec_charge_rearm_time=4,
        refuel_duration=5000, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol(default_rearm_minions=consts.ApiRearmMinion.on_first_empty)
    api_fit = api_sol.create_fit()
    api_fighter1 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    api_fighter2 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(836.561099), 0, 0, 0]
    # Action
    api_fighter2.change_fighter(rearm_minion_override=consts.ApiRearmMinion.disabled)
    # Verification
    api_fighter1_dmg_stats = api_fighter1.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fighter1_dmg_stats.dps == [approx(418.280549), 0, 0, 0]
    api_fighter2_dmg_stats = api_fighter2.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fighter2_dmg_stats.dps == [approx(334.125), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(752.405549), 0, 0, 0]
    # Action
    api_fighter2.change_fighter(rearm_minion_override=None)
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(836.561099), 0, 0, 0]


def test_autocharge_rearm(client, consts):
    # Damage of bombs depends on settings of the fighter which launches them
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_bomb_id = make_eve_bomb(client=client, basic_info=eve_basic_info, dmgs=(0, 0, 0, 640), volume=10)
    eve_fighter_id = make_eve_fighter_lr(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(0, 0, 0, 265), prm_dmg_mult=3.515625, prm_cycle_time=8000,
        sec_bomb_type_id=eve_bomb_id, sec_cycle_time=60000, sec_charge_count=5, sec_charge_rearm_time=20,
        refuel_duration=2000, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol(default_rearm_minions=consts.ApiRearmMinion.on_first_empty)
    api_fit = api_sol.create_fit()
    api_fighter1 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.bomb_abil_id: True})
    api_fighter2 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.bomb_abil_id: True})
    # Verification
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, approx(1146.60427)]
    # Action
    api_fighter2.change_fighter(rearm_minion_override=consts.ApiRearmMinion.disabled)
    # Verification
    api_fighter1_dmg_stats = api_fighter1.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=None), charges=consts.ApiStatItemCharges.include)])).dmg.one()
    assert api_fighter1_dmg_stats.dps == [0, 0, 0, approx(573.302135)]
    api_fighter2_dmg_stats = api_fighter2.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=None), charges=consts.ApiStatItemCharges.include)])).dmg.one()
    assert api_fighter2_dmg_stats.dps == [0, 0, 0, approx(698.730469)]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=None))])).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, approx(1272.032604)]


def test_autocharge_fighter_count(client, consts):
    # Bombs themselves are the same, but squads which launch them have different size
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_bomb_id = make_eve_bomb(client=client, basic_info=eve_basic_info, dmgs=(0, 0, 0, 640), volume=10)
    eve_fighter_id = make_eve_fighter_lr(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(0, 0, 0, 265), prm_dmg_mult=3.515625, prm_cycle_time=8000,
        sec_bomb_type_id=eve_bomb_id, sec_cycle_time=60000,
        sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter1 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.bomb_abil_id: True})
    api_fighter2 = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.bomb_abil_id: True},
        count_override=4)
    # Verification
    api_fighter1_dmg_stats = api_fighter1.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(charges=consts.ApiStatItemCharges.include)])).dmg.one()
    assert api_fighter1_dmg_stats.dps == [0, 0, 0, approx(762.730469)]
    assert api_fighter1_dmg_stats.volley == [0, 0, 0, approx(9429.84375)]
    api_fighter2_dmg_stats = api_fighter2.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(charges=consts.ApiStatItemCharges.include)])).dmg.one()
    assert api_fighter2_dmg_stats.dps == [0, 0, 0, approx(508.486979)]
    assert api_fighter2_dmg_stats.volley == [0, 0, 0, approx(6286.5625)]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, approx(1271.217448)]
    assert api_fit_dmg_stats.volley == [0, 0, 0, approx(15716.40625)]


def test_position(client, consts):
    # Position and speed of drones matter only for applied damage
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_drone_id = make_eve_drone(
        client=client, basic_info=eve_basic_info, dmgs=(0, 0, 64, 0), dmg_mult=8.6, cycle_time=4000,
        range_optimal=6000, range_falloff=5000, tracking=0.97, sig_resolution=400, speed_chase=2670, radius=35)
    eve_tgt_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, speed=1600, sig_radius=126, radius=215)
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_drone1 = api_src_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_src_drone2 = api_src_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_src_drone3 = api_src_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_tgt_ship_id, coordinates=(0, 11250, 0), movement=(0, 0, 0))
    # Verification
    api_src_fit_dmg_stats = api_src_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_fit_dmg_stats.dps == [0, 0, approx(163.07664), 0]
    # Action
    api_src_drone2.change_drone(coordinates=(0, 5000, 0))
    # Verification
    api_src_drone1_dmg_stats = api_src_drone1.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_drone1_dmg_stats.dps == [0, 0, approx(54.35888), 0]
    api_src_drone2_dmg_stats = api_src_drone2.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_drone2_dmg_stats.dps == [0, 0, approx(139.67088), 0]
    api_src_fit_dmg_stats = api_src_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_fit_dmg_stats.dps == [0, 0, approx(248.38864), 0]
    # Action
    api_src_drone2.change_drone(coordinates=(0, 0, 0))
    api_src_drone3.change_drone(movement=(0, 0, 1))
    # Verification
    api_src_drone3_dmg_stats = api_src_drone3.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_drone3_dmg_stats.dps == [0, 0, approx(33.089552), 0]
    api_src_fit_dmg_stats = api_src_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id)])).dmg.one()
    assert api_src_fit_dmg_stats.dps == [0, 0, approx(141.807312), 0]


def test_raw_and_applied(client, consts):
    # Raw damage of both drones is the same, applied one is not; both kinds are in one request
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_drone_id = make_eve_drone(
        client=client, basic_info=eve_basic_info, dmgs=(0, 0, 64, 0), dmg_mult=8.6, cycle_time=4000,
        range_optimal=6000, range_falloff=5000, tracking=0.97, sig_resolution=400, speed_chase=2670, radius=35)
    eve_tgt_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, speed=1600, sig_radius=126, radius=215)
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_src_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging, coordinates=(0, 5000, 0))
    api_fleet = api_sol.create_fleet(fit_ids=[api_src_fit.id])
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_tgt_ship_id, coordinates=(0, 11250, 0), movement=(0, 0, 0))
    api_options = [
        StatsOptionFitDmg(),
        StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id),
        StatsOptionFitDmg()]
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=api_options))
    assert [dmg.dps for dmg in api_fleet_stats.dmg] == [
        [0, 0, approx(279.34176), 0],
        [0, 0, approx(194.02976), 0],
        [0, 0, approx(279.34176), 0]]
    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(dmg=api_options))
    assert [dmg.dps for dmg in api_src_fit_stats.dmg] == [
        [0, 0, approx(279.34176), 0],
        [0, 0, approx(194.02976), 0],
        [0, 0, approx(279.34176), 0]]


def test_many_kinds(client, consts):
    # Equal items are searched for in another way when there are more than 16 different ones
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_module_ids = [
        make_eve_turret_proj(
            client=client, basic_info=eve_basic_info, dmg_mult=dmg_mult,
            capacity=1, cycle_time=1000, reload_time=10000)
        for dmg_mult in range(1, 21)]
    eve_charge_id = make_eve_charge_normal(client=client, basic_info=eve_basic_info, dmgs=(10, 0, 0, 0), volume=0.01)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_modules = [
        api_fit.add_module(
            type_id=eve_module_id,
            state=consts.ApiModuleState.active,
            charge_type_id=eve_charge_id)
        for eve_module_id in eve_module_ids * 2]
    api_options = [StatsOptionFitDmg(crits=consts.ApiStatCrits.exclude)]
    # Verification - 2 turrets of each kind, 10 to 200 DPS
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=api_options)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(4200), 0, 0, 0]
    # Action
    for api_module in api_modules[:3]:
        api_module.remove()
    # Verification - without 10, 20 and 30 DPS
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=api_options)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(4140), 0, 0, 0]
