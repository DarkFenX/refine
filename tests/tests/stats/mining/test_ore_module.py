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
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]
    # Action
    api_module.change_module(state=consts.ApiModuleState.online)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(), StatsOptionItemMining(state=consts.ApiStatItemState.switch)]))
    api_module_mps_normal, api_module_mps_ignored = api_module_stats.mps
    assert api_module_mps_normal.ore == [0, 0]
    assert api_module_mps_ignored.ore == [approx(23.942308), approx(37.846154)]
    # Action
    api_module.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]


def test_stacking(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fit1.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fit2 = api_sol.create_fit()
    api_fit2.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit1.id, api_fit2.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(71.826923), approx(113.538462)]
    api_fit1_stats = api_fit1.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit1_stats.mps.one().ore == [approx(47.884615), approx(75.692308)]
    api_fit2_stats = api_fit2.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit2_stats.mps.one().ore == [approx(23.942308), approx(37.846154)]


def test_mission(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - default is non-mission ore, for mission ore crit and waste are disabled
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(),
             StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
             StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_fleet_stats.mps.map(lambda i: i.ore) == [
        [approx(23.942308), approx(37.846154)],
        [approx(23.076923), approx(23.076923)],
        [approx(23.942308), approx(37.846154)]]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        mps=[StatsOptionFitMining(),
             StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
             StatsOptionFitMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_fit_stats.mps.map(lambda i: i.ore) == [
        [approx(23.942308), approx(37.846154)],
        [approx(23.076923), approx(23.076923)],
        [approx(23.942308), approx(37.846154)]]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(),
             StatsOptionItemMining(resource_kind=consts.ApiStatMiningResourceKind.mission),
             StatsOptionItemMining(resource_kind=consts.ApiStatMiningResourceKind.regular)]))
    assert api_module_stats.mps.map(lambda i: i.ore) == [
        [approx(23.942308), approx(37.846154)],
        [approx(23.076923), approx(23.076923)],
        [approx(23.942308), approx(37.846154)]]


def test_crit_chance(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 2.5,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(80.769231), approx(37.846154)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [approx(80.769231), approx(37.846154)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [approx(80.769231), approx(37.846154)]


def test_waste_chance(client, consts):
    # Test that waste chance of >100% is properly processed
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_waste_chance_attr_id: 250,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(23.076923), approx(46.153846)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [approx(23.076923), approx(46.153846)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [approx(23.076923), approx(46.153846)]


def test_no_waste(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 0,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_module2_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 0},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [approx(47.884615), approx(46.153846)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [approx(47.884615), approx(46.153846)]
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module1_stats.mps.one().ore == [approx(23.942308), approx(23.076923)]
    api_module2_stats = api_module2.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module2_stats.mps.one().ore == [approx(23.942308), approx(23.076923)]


def test_item_kind(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds()),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=False, module=True)),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=True, module=False))]))
    assert api_fleet_stats.mps.map(lambda i: i.ore) == [
        [approx(23.942308), approx(37.846154)],
        [approx(23.942308), approx(37.846154)],
        [approx(23.942308), approx(37.846154)],
        [0, 0]]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[
        StatsOptionFitMining(),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds()),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=False, module=True)),
        StatsOptionFitMining(item_kinds=StatMiningItemKinds(default=True, module=False))]))
    assert api_fit_stats.mps.map(lambda i: i.ore) == [
        [approx(23.942308), approx(37.846154)],
        [approx(23.942308), approx(37.846154)],
        [approx(23.942308), approx(37.846154)],
        [0, 0]]


def test_time_chargeable(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_dmg_flag_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystals_get_damaged)
    eve_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_chance)
    eve_dmg_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_damage)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 66.6,
            eve_cycle_time_attr_id: 32500,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 93,
            eve_waste_mult_attr_id: 29,
            eve_capacity_attr_id: 10,
            eve_reload_attr_id: 0.01},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(attrs={
        eve_volume_attr_id: 10,
        eve_hp_attr_id: 1,
        eve_dmg_flag_attr_id: 1,
        eve_chance_attr_id: 0.075,
        eve_dmg_attr_id: 0.05})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - burst stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fleet_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fit_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.burst())]))
    assert api_module_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    # Sim without specified time - looped stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fleet_stats.mps.one().ore == [approx(2.125831), approx(57.310355)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fit_stats.mps.one().ore == [approx(2.125831), approx(57.310355)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=None))]))
    assert api_module_stats.mps.one().ore == [approx(2.125831), approx(57.310355)]
    # Sim with time when first cycle is about to complete
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=32))]))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=32))]))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=32))]))
    assert api_module_stats.mps.one().ore == [0, 0]
    # Sim with time when first cycle just finished
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=33))]))
    assert api_fleet_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=33))]))
    assert api_fit_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=33))]))
    assert api_module_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]
    # Action
    api_module.change_module(charge_type_id=None)
    # Verification - burst stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fleet_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fit_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.burst())]))
    assert api_module_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    # Sim without specified time - looped stats. Without charge, mining module is allowed to cycle
    # infinitely, so has the same sim value as burst
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fleet_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fit_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=None))]))
    assert api_module_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]


def test_time_charge_mods(client, consts):
    # Charge changes how module mines, but only until it is destroyed. Numbers are of modulated
    # strip miner II and simple asteroid mining crystal type B II
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_yield_mod_attr_id = client.mk_eve_attr()
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_chance_mod_attr_id = client.mk_eve_attr()
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_cycle_time_mod_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_dmg_flag_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystals_get_damaged)
    eve_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_chance)
    eve_dmg_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_damage)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 120,
            eve_cycle_time_attr_id: 45000,
            eve_crit_chance_attr_id: 0.01,
            eve_crit_bonus_attr_id: 2,
            eve_waste_chance_attr_id: 34,
            eve_waste_mult_attr_id: 1,
            eve_capacity_attr_id: 10,
            eve_reload_attr_id: 0.01},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_yield_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_yield_mod_attr_id,
        affectee_attr_id=eve_yield_attr_id)
    eve_waste_chance_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_waste_chance_mod_attr_id,
        affectee_attr_id=eve_waste_chance_attr_id)
    eve_cycle_time_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_cycle_time_mod_attr_id,
        affectee_attr_id=eve_cycle_time_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_yield_mod, eve_waste_chance_mod, eve_cycle_time_mod])
    # Charge survives for 400 cycles
    eve_charge_id = client.mk_eve_item(
        attrs={
            eve_volume_attr_id: 10,
            eve_hp_attr_id: 1,
            eve_dmg_flag_attr_id: 1,
            eve_chance_attr_id: 0.05,
            eve_dmg_attr_id: 0.05,
            eve_yield_mod_attr_id: 1.8,
            eve_waste_chance_mod_attr_id: 30,
            eve_cycle_time_mod_attr_id: 0.8},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    stat_options = FitStatsOptions(mps=[
        StatsOptionFitMining(time=StatTime.burst()),
        StatsOptionFitMining(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
        StatsOptionFitMining(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionFitMining(time=StatTime.sim(time=21620, optional_reloads=consts.ApiOptionalReload.disabled))])
    # Verification - with charge cycle takes 36 seconds, without it 45 seconds. Limited time is
    # enough for 400 cycles with charge and 160 cycles without it
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert [mps.ore for mps in api_fit_stats.mps] == [
        [approx(6.12), approx(9.84)],
        [approx(6.119575), approx(9.839317)],
        [approx(2.72), approx(3.573333)],
        [approx(4.982054), approx(7.743941)]]
    # Action
    api_module.change_module(charge_type_id=None)
    # Verification
    api_fit_stats = api_fit.get_stats(options=stat_options)
    assert [mps.ore for mps in api_fit_stats.mps] == [
        [approx(2.72), approx(3.573333)],
        [approx(2.72), approx(3.573333)],
        [approx(2.72), approx(3.573333)],
        [approx(2.717484), approx(3.570028)]]


def test_time_charge_too_big(client, consts):
    # Charge which does not fit into module changes nothing about how it mines. Numbers are of
    # modulated strip miner II and simple asteroid mining crystal type B II, except for volume
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_yield_mod_attr_id = client.mk_eve_attr()
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_chance_mod_attr_id = client.mk_eve_attr()
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_cycle_time_mod_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_dmg_flag_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystals_get_damaged)
    eve_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_chance)
    eve_dmg_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystal_volatility_damage)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 120,
            eve_cycle_time_attr_id: 45000,
            eve_crit_chance_attr_id: 0.01,
            eve_crit_bonus_attr_id: 2,
            eve_waste_chance_attr_id: 34,
            eve_waste_mult_attr_id: 1,
            eve_capacity_attr_id: 10,
            eve_reload_attr_id: 0.01},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_yield_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_yield_mod_attr_id,
        affectee_attr_id=eve_yield_attr_id)
    eve_waste_chance_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_waste_chance_mod_attr_id,
        affectee_attr_id=eve_waste_chance_attr_id)
    eve_cycle_time_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_cycle_time_mod_attr_id,
        affectee_attr_id=eve_cycle_time_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_yield_mod, eve_waste_chance_mod, eve_cycle_time_mod])
    eve_charge_id = client.mk_eve_item(
        attrs={
            eve_volume_attr_id: 15,
            eve_hp_attr_id: 1,
            eve_dmg_flag_attr_id: 1,
            eve_chance_attr_id: 0.05,
            eve_dmg_attr_id: 0.05,
            eve_yield_mod_attr_id: 1.8,
            eve_waste_chance_mod_attr_id: 30,
            eve_cycle_time_mod_attr_id: 0.8},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[
        StatsOptionFitMining(time=StatTime.burst()),
        StatsOptionFitMining(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
        StatsOptionFitMining(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled))]))
    assert [mps.ore for mps in api_fit_stats.mps] == [
        [approx(2.72), approx(3.573333)],
        [approx(2.72), approx(3.573333)],
        [approx(2.72), approx(3.573333)]]


def test_time_unchargeable(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 66.6,
            eve_cycle_time_attr_id: 32500,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 93,
            eve_waste_mult_attr_id: 29,
            eve_capacity_attr_id: 0},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - burst stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fleet_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.burst())]))
    assert api_fit_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.burst())]))
    assert api_module_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    # Sim without specified time - looped stats
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fleet_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=None))]))
    assert api_fit_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=None))]))
    assert api_module_stats.mps.one().ore == [approx(2.126077), approx(57.316985)]
    # Sim with time when first cycle is about to complete
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=32))]))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=32))]))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=32))]))
    assert api_module_stats.mps.one().ore == [0, 0]
    # Sim with time when first cycle just finished
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(
        mps=[StatsOptionFitMining(time=StatTime.sim(time=33))]))
    assert api_fleet_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=[StatsOptionFitMining(time=StatTime.sim(time=33))]))
    assert api_fit_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(
        mps=[StatsOptionItemMining(time=StatTime.sim(time=33))]))
    assert api_module_stats.mps.one().ore == [approx(2.093864), approx(56.448545)]


def test_other_mining_kinds(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ice == [0, 0]
    assert api_fleet_stats.mps.one().gas == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ice == [0, 0]
    assert api_fit_stats.mps.one().gas == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ice == [0, 0]
    assert api_module_stats.mps.one().gas == [0, 0]


def test_cycle_time_zero(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 0,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [0, 0]


def test_cycle_time_absent(client, consts):
    eve_yield_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_amount)
    eve_crit_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_chance)
    eve_crit_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_crit_bonus_yield)
    eve_waste_chance_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_waste_probability)
    eve_waste_mult_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mining_wasted_volume_mult)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(id_=consts.EveEffect.mining_laser, cat_id=consts.EveEffCat.target)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_yield_attr_id: 600,
            eve_cycle_time_attr_id: 26000,
            eve_crit_chance_attr_id: 0.015,
            eve_crit_bonus_attr_id: 2.5,
            eve_waste_chance_attr_id: 64,
            eve_waste_mult_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps.one().ore == [0, 0]


def test_item_not_loaded(client, consts):
    eve_module_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(mps=True))
    assert api_fleet_stats.mps.one().ore == [0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(mps=True))
    assert api_fit_stats.mps.one().ore == [0, 0]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(mps=True))
    assert api_module_stats.mps is None
