from fw import approx
from fw.api import (
    FitStatsOptions,
    FleetStatsOptions,
    ItemStatsOptions,
    StatOutRepItemKinds,
    StatsOptionFitOutRps,
    StatsOptionItemOutRps,
    StatTime,
)
from tests.stats.tank import (
    make_eve_drone_shield,
    make_eve_remote_asb,
    make_eve_remote_sb,
    make_eve_tankable,
    setup_tank_basics,
)


def test_state(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_module_normal_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=8000)
    eve_module_ancil_id = make_eve_remote_asb(client=client, basic_info=eve_basic_info, rep_amount=950, cycle_time=8000)
    eve_drone_id = make_eve_drone_shield(client=client, basic_info=eve_basic_info, rep_amount=72, cycle_time=5000)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module_normal = api_fit.add_module(type_id=eve_module_normal_id, state=consts.ApiModuleState.active)
    api_module_ancil = api_fit.add_module(type_id=eve_module_ancil_id, state=consts.ApiModuleState.active)
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(196.65)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == approx(196.65)
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_normal_stats.outgoing_rps.one().shield == approx(63.5)
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_ancil_stats.outgoing_rps.one().shield == approx(118.75)
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_drone_stats.outgoing_rps.one().shield == approx(14.4)
    # Action
    api_module_normal.change_module(state=consts.ApiModuleState.online)
    api_module_ancil.change_module(state=consts.ApiModuleState.online)
    api_drone.change_drone(state=consts.ApiMinionState.in_space)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == 0
    api_stat_options = [
        StatsOptionItemOutRps(state=consts.ApiStatItemState.retain),
        StatsOptionItemOutRps(state=consts.ApiStatItemState.switch)]
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=api_stat_options))
    assert api_module_normal_stats.outgoing_rps.map(lambda i: i.shield) == [0, approx(63.5)]
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=api_stat_options))
    assert api_module_ancil_stats.outgoing_rps.map(lambda i: i.shield) == [0, approx(118.75)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=api_stat_options))
    assert api_drone_stats.outgoing_rps.map(lambda i: i.shield) == [0, approx(14.4)]
    # Action
    api_module_normal.change_module(state=consts.ApiModuleState.active)
    api_module_ancil.change_module(state=consts.ApiModuleState.active)
    api_drone.change_drone(state=consts.ApiMinionState.engaging)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(196.65)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == approx(196.65)
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_normal_stats.outgoing_rps.one().shield == approx(63.5)
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_ancil_stats.outgoing_rps.one().shield == approx(118.75)
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_drone_stats.outgoing_rps.one().shield == approx(14.4)


def test_hp_limit_and_resist(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_ship1_id = make_eve_tankable(client=client, basic_info=eve_basic_info, hps=(200, 1000, 1000), rr_resist=0.5)
    eve_ship2_id = make_eve_tankable(client=client, basic_info=eve_basic_info, hps=(200, 1000, 1000), rr_resist=0.3)
    eve_module_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=8000)
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_module = api_src_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_ship1_id)
    api_fleet = api_sol.create_fleet(fit_ids=[api_src_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(25)
    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_fit_stats.outgoing_rps.one().shield == approx(25)
    api_src_module_stats = api_src_module.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_module_stats.outgoing_rps.one().shield == approx(25)
    # Action
    api_tgt_ship.change_ship(type_id=eve_ship2_id)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(19.05)
    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_fit_stats.outgoing_rps.one().shield == approx(19.05)
    api_src_module_stats = api_src_module.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_module_stats.outgoing_rps.one().shield == approx(19.05)


def test_hp_limit_and_range(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_src_ship_id = make_eve_tankable(client=client, basic_info=eve_basic_info, radius=150)
    eve_tgt_ship_id = make_eve_tankable(client=client, basic_info=eve_basic_info, hps=(200, 1000, 1000), radius=120)
    eve_module_id = make_eve_remote_sb(
        client=client, basic_info=eve_basic_info,
        rep_amount=508, cycle_time=8000, optimal_range=7250, falloff_range=10875)
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_fit.set_ship(type_id=eve_src_ship_id, coordinates=(0, 0, 0))
    api_src_module = api_src_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_tgt_ship_id, coordinates=(0, 18395, 0))
    api_fleet = api_sol.create_fleet(fit_ids=[api_src_fit.id])
    # Verification - range is close enough to be limited by HP
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(25)
    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_fit_stats.outgoing_rps.one().shield == approx(25)
    api_src_module_stats = api_src_module.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_module_stats.outgoing_rps.one().shield == approx(25)
    # Action
    api_tgt_ship.change_ship(coordinates=(0, 29270, 0))
    # Verification - range is far enough not to be limited by range
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(3.96875)
    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_fit_stats.outgoing_rps.one().shield == approx(3.96875)
    api_src_module_stats = api_src_module.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(projectee_item_id=api_tgt_ship.id)]))
    assert api_src_module_stats.outgoing_rps.one().shield == approx(3.96875)


def test_item_kind(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_module_normal_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=8000)
    eve_module_ancil_id = make_eve_remote_asb(client=client, basic_info=eve_basic_info, rep_amount=950, cycle_time=8000)
    eve_drone_id = make_eve_drone_shield(client=client, basic_info=eve_basic_info, rep_amount=72, cycle_time=5000)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_normal_id, state=consts.ApiModuleState.active)
    api_fit.add_module(type_id=eve_module_ancil_id, state=consts.ApiModuleState.active)
    api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(),
        StatsOptionFitOutRps(item_kinds=StatOutRepItemKinds(default=False, module=True)),
        StatsOptionFitOutRps(item_kinds=StatOutRepItemKinds(default=False, minion=True))]))
    api_fleet_rrps_default, api_fleet_rrps_module, api_fleet_rrps_minion = api_fleet_stats.outgoing_rps
    assert api_fleet_rrps_default.shield == approx(196.65)
    assert api_fleet_rrps_module.shield == approx(182.25)
    assert api_fleet_rrps_minion.shield == approx(14.4)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(),
        StatsOptionFitOutRps(item_kinds=StatOutRepItemKinds(default=False, module=True)),
        StatsOptionFitOutRps(item_kinds=StatOutRepItemKinds(default=False, minion=True))]))
    api_fit_rrps_default, api_fit_rrps_module, api_fit_rrps_minion = api_fit_stats.outgoing_rps
    assert api_fit_rrps_default.shield == approx(196.65)
    assert api_fit_rrps_module.shield == approx(182.25)
    assert api_fit_rrps_minion.shield == approx(14.4)


def test_time(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_module_normal_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=8000)
    eve_module_ancil_id = make_eve_remote_asb(
        client=client, basic_info=eve_basic_info, rep_amount=950, cycle_time=8000, capacity=42, reload_time=60000)
    eve_charge_id = client.mk_eve_item(attrs={eve_basic_info.volume_attr_id: 4.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module_normal = api_fit.add_module(type_id=eve_module_normal_id, state=consts.ApiModuleState.active)
    api_module_ancil = api_fit.add_module(
        type_id=eve_module_ancil_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - burst stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.burst())]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(182.25)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.burst())]))
    assert api_fit_stats.outgoing_rps.one().shield == approx(182.25)
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.burst())]))
    assert api_module_normal_stats.outgoing_rps.one().shield == approx(63.5)
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.burst())]))
    assert api_module_ancil_stats.outgoing_rps.one().shield == approx(118.75)
    # Sim without specified time - looped stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fleet_stats.outgoing_rps.map(lambda i: i.shield) == [approx(182.25), approx(128.272727)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fit_stats.outgoing_rps.map(lambda i: i.shield) == [approx(182.25), approx(128.272727)]
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=[
        StatsOptionItemOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionItemOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_module_normal_stats.outgoing_rps.map(lambda i: i.shield) == [approx(63.5), approx(63.5)]
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=[
        StatsOptionItemOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionItemOutRps(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_module_ancil_stats.outgoing_rps.map(lambda i: i.shield) == [approx(118.75), approx(64.772727)]
    # Sim with time right after first cycle has started
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.sim(time=1))]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(1458)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.sim(time=1))]))
    assert api_fit_stats.outgoing_rps.one().shield == approx(1458)
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.sim(time=1))]))
    assert api_module_normal_stats.outgoing_rps.one().shield == approx(508)
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.sim(time=1))]))
    assert api_module_ancil_stats.outgoing_rps.one().shield == approx(950)
    # Sim with time right after second cycle has started
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.sim(time=9))]))
    assert api_fleet_stats.outgoing_rps.one().shield == approx(324)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        outgoing_rps=[StatsOptionFitOutRps(time=StatTime.sim(time=9))]))
    assert api_fit_stats.outgoing_rps.one().shield == approx(324)
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.sim(time=9))]))
    assert api_module_normal_stats.outgoing_rps.one().shield == approx(112.888889)
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(
        outgoing_rps=[StatsOptionItemOutRps(time=StatTime.sim(time=9))]))
    assert api_module_ancil_stats.outgoing_rps.one().shield == approx(211.111111)
    # Sim with time when ASB exhausted its clip
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fleet_stats.outgoing_rps.map(lambda i: i.shield) == [approx(185.823529), approx(148.568627)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fit_stats.outgoing_rps.map(lambda i: i.shield) == [approx(185.823529), approx(148.568627)]
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=[
        StatsOptionItemOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionItemOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_module_normal_stats.outgoing_rps.map(lambda i: i.shield) == [approx(64.745098), approx(64.745098)]
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=[
        StatsOptionItemOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionItemOutRps(time=StatTime.sim(time=102, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_module_ancil_stats.outgoing_rps.map(lambda i: i.shield) == [approx(121.078431), approx(83.823529)]


def test_time_charge_range(client, consts):
    # Charge changes range, but only for as long as there is any
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_range_bonus_attr_id = client.mk_eve_attr()
    eve_ship_id = make_eve_tankable(client=client, basic_info=eve_basic_info, hps=(1000, 1000, 1000))
    eve_module_id = make_eve_remote_asb(
        client=client, basic_info=eve_basic_info, rep_amount=100, cycle_time=10000, capacity=50, optimal_range=10000)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_range_bonus_attr_id,
        affectee_attr_id=eve_basic_info.rr_optimal_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge_long_id = client.mk_eve_item(
        attrs={eve_basic_info.volume_attr_id: 10, eve_range_bonus_attr_id: 10000},
        eff_ids=[eve_charge_effect_id])
    eve_charge_short_id = client.mk_eve_item(
        attrs={eve_basic_info.volume_attr_id: 10, eve_range_bonus_attr_id: -5000},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_fit.set_ship(type_id=eve_ship_id, coordinates=(0, 0, 0))
    api_src_module = api_src_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_long_id)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_ship_id, coordinates=(0, 15000, 0))
    stat_options = FitStatsOptions(outgoing_rps=[
        StatsOptionFitOutRps(projectee_item_id=api_tgt_ship.id, time=StatTime.burst()),
        StatsOptionFitOutRps(
            projectee_item_id=api_tgt_ship.id,
            time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitOutRps(
            projectee_item_id=api_tgt_ship.id,
            time=StatTime.sim(time=95, optional_reloads=consts.ApiOptionalReload.disabled))])
    # Verification - only the first 5 cycles reach the target, since they have charge
    api_src_fit_stats = api_src_fit.get_stats(options=stat_options)
    assert [rps.shield for rps in api_src_fit_stats.outgoing_rps] == [approx(10), 0, approx(5.263158)]
    # Action
    api_tgt_ship.change_ship(coordinates=(0, 7500, 0))
    # Verification - in range regardless of charge
    api_src_fit_stats = api_src_fit.get_stats(options=stat_options)
    assert [rps.shield for rps in api_src_fit_stats.outgoing_rps] == [approx(10), approx(10), approx(10.526316)]
    # Action
    api_src_module.change_module(charge_type_id=eve_charge_short_id)
    # Verification - the first 5 cycles do not reach the target because of charge, but the rest do
    api_src_fit_stats = api_src_fit.get_stats(options=stat_options)
    assert [rps.shield for rps in api_src_fit_stats.outgoing_rps] == [0, approx(10), approx(5.263158)]


def test_zero_cycle_time(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts)
    eve_module_normal_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=0)
    eve_module_ancil_id = make_eve_remote_asb(client=client, basic_info=eve_basic_info, rep_amount=950, cycle_time=0)
    eve_drone_id = make_eve_drone_shield(client=client, basic_info=eve_basic_info, rep_amount=72, cycle_time=0)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module_normal = api_fit.add_module(type_id=eve_module_normal_id, state=consts.ApiModuleState.active)
    api_module_ancil = api_fit.add_module(type_id=eve_module_ancil_id, state=consts.ApiModuleState.active)
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == 0
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_normal_stats.outgoing_rps.one().shield == 0
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_ancil_stats.outgoing_rps.one().shield == 0
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_drone_stats.outgoing_rps.one().shield == 0


def test_no_cycle_time(client, consts):
    eve_basic_info = setup_tank_basics(client=client, consts=consts, effect_duration=False)
    eve_module_normal_id = make_eve_remote_sb(client=client, basic_info=eve_basic_info, rep_amount=508, cycle_time=8000)
    eve_module_ancil_id = make_eve_remote_asb(client=client, basic_info=eve_basic_info, rep_amount=950, cycle_time=8000)
    eve_drone_id = make_eve_drone_shield(client=client, basic_info=eve_basic_info, rep_amount=72, cycle_time=5000)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module_normal = api_fit.add_module(type_id=eve_module_normal_id, state=consts.ApiModuleState.active)
    api_module_ancil = api_fit.add_module(type_id=eve_module_ancil_id, state=consts.ApiModuleState.active)
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == 0
    api_module_normal_stats = api_module_normal.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_normal_stats.outgoing_rps.one().shield == 0
    api_module_ancil_stats = api_module_ancil.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_ancil_stats.outgoing_rps.one().shield == 0
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_drone_stats.outgoing_rps.one().shield == 0


def test_item_not_loaded(client, consts):
    setup_tank_basics(client=client, consts=consts)
    eve_item_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_item_id, state=consts.ApiModuleState.active)
    api_drone = api_fit.add_drone(type_id=eve_item_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(outgoing_rps=True))
    assert api_fleet_stats.outgoing_rps.one().shield == 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(outgoing_rps=True))
    assert api_fit_stats.outgoing_rps.one().shield == 0
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_module_stats.outgoing_rps is None
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(outgoing_rps=True))
    assert api_drone_stats.outgoing_rps is None
