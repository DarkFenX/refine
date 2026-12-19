from fw import approx
from fw.api import (
    FitStatsOptions,
    FleetStatsOptions,
    ItemStatsOptions,
    StatMiningItemKinds,
    StatsOptionFitMining,
    StatsOptionItemMining,
    StatTime,
)


def test_state(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    # Action
    api_drone.change_drone(state=consts.ApiMinionState.in_space)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [0, 0]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(), StatsOptionItemMining(state=consts.ApiStatItemState.switch)]))
    api_drone_mps_normal, api_drone_mps_ignored = api_drone_stats.mps
    assert api_drone_mps_normal.ice == [0, 0]
    assert api_drone_mps_ignored.ice == [approx(45.514024), approx(72.822438)]
    # Action
    api_drone.change_drone(state=consts.ApiMinionState.engaging)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]


def test_stacking(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fit1.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fit2 = api_sol.create_fit()
    api_fit2.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit1.id, api_fit2.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [approx(136.542072), approx(218.467315)]
    api_fit1_stats = api_fit1.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit1_stats.mps.one().ice == [approx(91.028048), approx(145.644877)]
    api_fit2_stats = api_fit2.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit2_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]


def test_mission(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - default is non-mission ore, for mission ore waste is disabled
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
        StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_fleet_stats.mps.map(lambda i: i.ice) == [
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(45.514024)],
        [approx(45.514024), approx(72.822438)]]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
        StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_fit_stats.mps.map(lambda i: i.ice) == [
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(45.514024)],
        [approx(45.514024), approx(72.822438)]]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=[
        StatsOptionItemMining(),
        StatsOptionItemMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
        StatsOptionItemMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_drone_stats.mps.map(lambda i: i.ice) == [
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(45.514024)],
        [approx(45.514024), approx(72.822438)]]


def test_waste_chance(client, consts):
    # Test that waste chance of >100% is properly processed
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 250,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [approx(45.514024), approx(91.028048)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [approx(45.514024), approx(91.028048)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one().ice == [approx(45.514024), approx(91.028048)]


def test_no_waste(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone1_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 0,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    eve_drone2_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 0},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone1 = api_fit.add_drone(type_id=eve_drone1_id, state=consts.ApiMinionState.engaging)
    api_drone2 = api_fit.add_drone(type_id=eve_drone2_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [approx(91.028048), approx(91.028048)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [approx(91.028048), approx(91.028048)]
    api_drone1_stats = api_drone1.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone1_stats.mps.one().ice == [approx(45.514024), approx(45.514024)]
    api_drone2_stats = api_drone2.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone2_stats.mps.one().ice == [approx(45.514024), approx(45.514024)]


def test_item_kind(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds()),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=False, minion=True)),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=True, minion=False))]))
    assert api_fleet_stats.mps.map(lambda i: i.ice) == [
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(72.822438)],
        [0, 0]]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds()),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=False, minion=True)),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=True, minion=False))]))
    assert api_fit_stats.mps.map(lambda i: i.ice) == [
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(72.822438)],
        [approx(45.514024), approx(72.822438)],
        [0, 0]]


def test_time(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - burst stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fleet_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fit_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=[StatsOptionItemMining(time=StatTime.burst())]))
    assert api_drone_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    # Sim without specified time - looped stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fleet_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fit_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=None))]))
    assert api_drone_stats.mps.one().ice == [approx(45.514024), approx(72.822438)]
    # Sim with time at the end of first cycle
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=21))]))
    assert api_fleet_stats.mps.one().ice == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=21))]))
    assert api_fit_stats.mps.one().ice == [0, 0]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=21))]))
    assert api_drone_stats.mps.one().ice == [0, 0]
    # Sim with time just after first cycle was completed
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=22))]))
    assert api_fleet_stats.mps.one().ice == [approx(45.454545), approx(72.727273)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=22))]))
    assert api_fit_stats.mps.one().ice == [approx(45.454545), approx(72.727273)]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=22))]))
    assert api_drone_stats.mps.one().ice == [approx(45.454545), approx(72.727273)]


def test_other_mining_kinds(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    assert api_fleet_stats.mps.one().gas == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [0, 0]
    assert api_fit_stats.mps.one().gas == [0, 0]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one().ore == [0, 0]
    assert api_drone_stats.mps.one().gas == [0, 0]


def test_cycle_time_zero(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 0,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [0, 0]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one() is None
    # Action
    api_drone.change_drone(state=consts.ApiMinionState.in_space)
    # Verification
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(), StatsOptionItemMining(state=consts.ApiStatItemState.switch)]))
    api_drone_mps_normal, api_drone_mps_ignored = api_drone_stats.mps
    assert api_drone_mps_normal.ice == [0, 0]
    assert api_drone_mps_ignored is None


def test_cycle_time_absent(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(id_=consts.EveEffect.mining, cat_id=consts.EveEffCat.target)
    eve_srq_id = client.mk_eve_attr(id_=consts.EveItem.ice_harvesting)
    eve_drone_id = client.mk_eve_drone(
        attrs={
            eve_yield_attr_id: 1000,
            eve_cycle_time_attr_id: 21971.25,
            eve_waste_chance_attr_id: 60,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id,
        srqs={eve_srq_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [0, 0]
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(mps=True))
    assert api_drone_stats.mps.one().ice == [0, 0]
