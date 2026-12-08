from fw import approx
from fw.api import (
    FitStatsOptions,
    FleetStatsOptions,
    ItemStatsOptions,
    StatDmgItemKinds,
    StatsOptionFitDmg,
    StatsOptionItemDmg,
    StatTime,
)
from tests.stats.dmg import make_eve_fighter_assault, setup_dmg_basics


def test_state(client, consts):
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(334.125), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(1670.625), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(334.125), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(1670.625), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(334.125), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(1670.625), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.in_space)
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [0, 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fit_dmg_stats.volley == [0, 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(), StatsOptionItemDmg(state=consts.ApiStatItemState.switch)]))
    api_fighter_dmg_normal, api_fighter_dmg_ignored = api_fighter_stats.dmg
    assert api_fighter_dmg_normal.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_normal.volley == [0, 0, 0, 0]
    assert api_fighter_dmg_ignored.dps == [approx(334.125), 0, 0, 0]
    assert api_fighter_dmg_ignored.volley == [approx(1670.625), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.engaging, abilities={eve_basic_info.missiles_abil_id: True})
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.in_bay)
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [0, 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fit_dmg_stats.volley == [0, 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(), StatsOptionItemDmg(state=consts.ApiStatItemState.switch)]))
    api_fighter_dmg_normal, api_fighter_dmg_ignored = api_fighter_stats.dmg
    assert api_fighter_dmg_normal.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_normal.volley == [0, 0, 0, 0]
    assert api_fighter_dmg_ignored.dps == [approx(551.239955), 0, 0, 0]
    assert api_fighter_dmg_ignored.volley == [approx(4710.234375), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.engaging, abilities={eve_basic_info.atkm_abil_id: False})
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(217.114955), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(3039.609375), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(217.114955), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(3039.609375), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(217.114955), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(3039.609375), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.in_space)
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [0, 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fit_dmg_stats.volley == [0, 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(), StatsOptionItemDmg(state=consts.ApiStatItemState.switch)]))
    api_fighter_dmg_normal, api_fighter_dmg_ignored = api_fighter_stats.dmg
    assert api_fighter_dmg_normal.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_normal.volley == [0, 0, 0, 0]
    assert api_fighter_dmg_ignored.dps == [approx(217.114955), 0, 0, 0]
    assert api_fighter_dmg_ignored.volley == [approx(3039.609375), 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.engaging, abilities={eve_basic_info.missiles_abil_id: False})
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [0, 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fit_dmg_stats.volley == [0, 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [0, 0, 0, 0]
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.in_space)
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [0, 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [0, 0, 0, 0]
    assert api_fit_dmg_stats.volley == [0, 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(), StatsOptionItemDmg(state=consts.ApiStatItemState.switch)]))
    api_fighter_dmg_normal, api_fighter_dmg_ignored = api_fighter_stats.dmg
    assert api_fighter_dmg_normal.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_normal.volley == [0, 0, 0, 0]
    assert api_fighter_dmg_ignored.dps == [0, 0, 0, 0]
    assert api_fighter_dmg_ignored.volley == [0, 0, 0, 0]


def test_stacking(client, consts):
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_fit1.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    api_fit2 = api_sol.create_fit()
    api_fit2.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit1.id, api_fit2.id])
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(1436.604911), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(11091.09375), 0, 0, 0]
    api_fit1_dmg_stats = api_fit1.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit1_dmg_stats.dps == [approx(885.364955), 0, 0, 0]
    assert api_fit1_dmg_stats.volley == [approx(6380.859375), 0, 0, 0]
    api_fit2_dmg_stats = api_fit2.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit2_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fit2_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]


def test_item_kind(client, consts):
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        speed=1500, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(),
        StatsOptionFitDmg(item_kinds=StatDmgItemKinds(default=True, minion_mobile=False)),
        StatsOptionFitDmg(item_kinds=StatDmgItemKinds(default=False, minion_mobile=True))]))
    api_fleet_dmg_default, api_fleet_dmg_disabled, api_fleet_dmg_enabled = api_fleet_stats.dmg
    assert api_fleet_dmg_default.dps == [approx(551.239955), 0, 0, 0]
    assert api_fleet_dmg_default.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_disabled.dps == [0, 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [0, 0, 0, 0]
    assert api_fleet_dmg_enabled.dps == [approx(551.239955), 0, 0, 0]
    assert api_fleet_dmg_enabled.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(),
        StatsOptionFitDmg(item_kinds=StatDmgItemKinds(default=True, minion_mobile=False)),
        StatsOptionFitDmg(item_kinds=StatDmgItemKinds(default=False, minion_mobile=True))]))
    api_fit_dmg_default, api_fit_dmg_disabled, api_fit_dmg_enabled = api_fit_stats.dmg
    assert api_fit_dmg_default.dps == [approx(551.239955), 0, 0, 0]
    assert api_fit_dmg_default.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_disabled.dps == [0, 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [0, 0, 0, 0]
    assert api_fit_dmg_enabled.dps == [approx(551.239955), 0, 0, 0]
    assert api_fit_dmg_enabled.volley == [approx(4710.234375), 0, 0, 0]


def test_time(client, consts):
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sec_charge_count=18, sec_charge_rearm_time=4,
        refuel_duration=5000, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification - burst stats
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.burst())])).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.burst())])).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(time=StatTime.burst())])).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(551.239955), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - sim without time. When rearm is disabled, secondary ability is ignored for DPS,
    # since it has finite charges. When rearm is enabled, fighter is recalled when last cycle of
    # secondary ability completes, and primary ability cycles as many full cycles as in-space
    # duration can fit
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fleet_dmg_disabled, api_fleet_dmg_rearm = api_fleet_stats.dmg
    assert api_fleet_dmg_disabled.dps == [approx(334.125), 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_rearm.dps == [approx(422.703455), 0, 0, 0]
    assert api_fleet_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fit_dmg_disabled, api_fit_dmg_rearm = api_fit_stats.dmg
    assert api_fit_dmg_disabled.dps == [approx(334.125), 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_rearm.dps == [approx(422.703455), 0, 0, 0]
    assert api_fit_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionItemDmg(time=StatTime.sim(time=None, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fighter_dmg_disabled, api_fighter_dmg_rearm = api_fighter_stats.dmg
    assert api_fighter_dmg_disabled.dps == [approx(334.125), 0, 0, 0]
    assert api_fighter_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_rearm.dps == [approx(422.703455), 0, 0, 0]
    assert api_fighter_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - time after first volleys of both abilities were launched
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=1))])).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(time=StatTime.sim(time=1))])).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(
        dmg=[StatsOptionItemDmg(time=StatTime.sim(time=1))])).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - time when one fighter is being rearmed, but the other one still haven't made an
    # additional attack, so numbers match
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=249, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=249, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fleet_dmg_disabled, api_fleet_dmg_rearm = api_fleet_stats.dmg
    assert api_fleet_dmg_disabled.dps == [approx(555.197666), 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_rearm.dps == [approx(555.197666), 0, 0, 0]
    assert api_fleet_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=254, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=254, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fit_dmg_disabled, api_fit_dmg_rearm = api_fit_stats.dmg
    assert api_fit_dmg_disabled.dps == [approx(550.845842), 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_rearm.dps == [approx(550.845842), 0, 0, 0]
    assert api_fit_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=254, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionItemDmg(time=StatTime.sim(time=254, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fighter_dmg_disabled, api_fighter_dmg_rearm = api_fighter_stats.dmg
    assert api_fighter_dmg_disabled.dps == [approx(550.845842), 0, 0, 0]
    assert api_fighter_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_rearm.dps == [approx(550.845842), 0, 0, 0]
    assert api_fighter_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - time after fighter is being rearmed in one case, and fires another primary
    # ability shot in the other
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fleet_dmg_disabled, api_fleet_dmg_rearm = api_fleet_stats.dmg
    assert api_fleet_dmg_disabled.dps == [approx(553.068237), 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_rearm.dps == [approx(546.542358), 0, 0, 0]
    assert api_fleet_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fit_dmg_disabled, api_fit_dmg_rearm = api_fit_stats.dmg
    assert api_fit_dmg_disabled.dps == [approx(553.068237), 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_rearm.dps == [approx(546.542358), 0, 0, 0]
    assert api_fit_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionItemDmg(time=StatTime.sim(time=256, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fighter_dmg_disabled, api_fighter_dmg_rearm = api_fighter_stats.dmg
    assert api_fighter_dmg_disabled.dps == [approx(553.068237), 0, 0, 0]
    assert api_fighter_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_rearm.dps == [approx(546.542358), 0, 0, 0]
    assert api_fighter_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - time when rearm is about to complete for rearm mode
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fleet_dmg_disabled, api_fleet_dmg_rearm = api_fleet_stats.dmg
    assert api_fleet_dmg_disabled.dps == [approx(504.984375), 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_rearm.dps == [approx(423.984375), 0, 0, 0]
    assert api_fleet_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fit_dmg_disabled, api_fit_dmg_rearm = api_fit_stats.dmg
    assert api_fit_dmg_disabled.dps == [approx(504.984375), 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_rearm.dps == [approx(423.984375), 0, 0, 0]
    assert api_fit_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionItemDmg(time=StatTime.sim(time=330, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fighter_dmg_disabled, api_fighter_dmg_rearm = api_fighter_stats.dmg
    assert api_fighter_dmg_disabled.dps == [approx(504.984375), 0, 0, 0]
    assert api_fighter_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_rearm.dps == [approx(423.984375), 0, 0, 0]
    assert api_fighter_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    # Verification - time when rearm is complete for rearm mode and volleys for both abilities are
    # out
    api_fleet_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fleet_dmg_disabled, api_fleet_dmg_rearm = api_fleet_stats.dmg
    assert api_fleet_dmg_disabled.dps == [approx(501.9423), 0, 0, 0]
    assert api_fleet_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fleet_dmg_rearm.dps == [approx(435.617705), 0, 0, 0]
    assert api_fleet_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fit_dmg_disabled, api_fit_dmg_rearm = api_fit_stats.dmg
    assert api_fit_dmg_disabled.dps == [approx(501.9423), 0, 0, 0]
    assert api_fit_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fit_dmg_rearm.dps == [approx(435.617705), 0, 0, 0]
    assert api_fit_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=[
        StatsOptionItemDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionItemDmg(time=StatTime.sim(time=332, rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    api_fighter_dmg_disabled, api_fighter_dmg_rearm = api_fighter_stats.dmg
    assert api_fighter_dmg_disabled.dps == [approx(501.9423), 0, 0, 0]
    assert api_fighter_dmg_disabled.volley == [approx(4710.234375), 0, 0, 0]
    assert api_fighter_dmg_rearm.dps == [approx(435.617705), 0, 0, 0]
    assert api_fighter_dmg_rearm.volley == [approx(4710.234375), 0, 0, 0]


def test_time_mixed(client, consts):
    # Time options of one request share built cycles; each option still has to get its own
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sec_charge_count=18, sec_charge_rearm_time=4,
        refuel_duration=5000, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    # Verification - burst, sim without override (sol default doesn't rearm), and sim with both
    # overrides
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.burst()),
        StatsOptionFitDmg(time=StatTime.sim()),
        StatsOptionFitDmg(time=StatTime.sim(rearm_minions=consts.ApiRearmMinion.disabled)),
        StatsOptionFitDmg(time=StatTime.sim(rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    assert api_fit_stats.dmg.map(lambda i: i.dps) == [
        [approx(551.239955), 0, 0, 0],
        [approx(334.125), 0, 0, 0],
        [approx(334.125), 0, 0, 0],
        [approx(422.703455), 0, 0, 0]]
    # Action
    api_fighter.change_fighter(rearm_minion_override=consts.ApiRearmMinion.on_first_empty)
    # Verification - sim without override now follows the fighter setting
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim()),
        StatsOptionFitDmg(time=StatTime.sim(rearm_minions=consts.ApiRearmMinion.disabled))]))
    assert api_fit_stats.dmg.map(lambda i: i.dps) == [
        [approx(422.703455), 0, 0, 0],
        [approx(334.125), 0, 0, 0]]


def test_time_float_error(client, consts):
    # In-space time of 47s is exactly 5 primary ability cycles of 9.4s, but 9.4 has no exact float
    # form. Count of cycles and time left after them have to agree, with no 6th cycle added
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(100, 0, 0, 0), prm_dmg_mult=1, prm_cycle_time=9400,
        sec_dmgs=(50, 0, 0, 0), sec_dmg_mult=1, sec_cycle_time=1000,
        sec_charge_count=47, sec_charge_rearm_time=4,
        refuel_duration=5000, sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True})
    # Verification - per 242s loop (47s in space, 195s of landing, refueling, rearming and
    # launching), each of 6 fighters does 47 secondary and 5 primary volleys
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=[
        StatsOptionFitDmg(time=StatTime.sim(rearm_minions=consts.ApiRearmMinion.on_first_empty))]))
    assert api_fit_stats.dmg.one().dps == [approx(70.661157), 0, 0, 0]


def test_count_override(client, consts):
    eve_basic_info = setup_dmg_basics(client=client, consts=consts)
    eve_fighter_id = make_eve_fighter_assault(
        client=client, basic_info=eve_basic_info,
        prm_dmgs=(108, 0, 0, 0), prm_dmg_mult=2.578125, prm_cycle_time=5000,
        sec_dmgs=(196.5, 0, 0, 0), sec_dmg_mult=2.578125, sec_cycle_time=14000,
        sq_size=6)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(
        type_id=eve_fighter_id,
        state=consts.ApiMinionState.engaging,
        abilities={eve_basic_info.missiles_abil_id: True},
        count_override=4)
    api_fleet = api_sol.create_fleet(fit_ids=[api_fit.id])
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(367.493304), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(3140.15625), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(367.493304), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(3140.15625), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(367.493304), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(3140.15625), 0, 0, 0]
    # Action
    api_fighter.change_fighter(count_override=8)
    # Verification
    api_fleet_dmg_stats = api_fleet.get_stats(options=FleetStatsOptions(dmg=True)).dmg.one()
    assert api_fleet_dmg_stats.dps == [approx(734.986607), 0, 0, 0]
    assert api_fleet_dmg_stats.volley == [approx(6280.3125), 0, 0, 0]
    api_fit_dmg_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True)).dmg.one()
    assert api_fit_dmg_stats.dps == [approx(734.986607), 0, 0, 0]
    assert api_fit_dmg_stats.volley == [approx(6280.3125), 0, 0, 0]
    api_fighter_dmg_stats = api_fighter.get_stats(options=ItemStatsOptions(dmg=True)).dmg.one()
    assert api_fighter_dmg_stats.dps == [approx(734.986607), 0, 0, 0]
    assert api_fighter_dmg_stats.volley == [approx(6280.3125), 0, 0, 0]
