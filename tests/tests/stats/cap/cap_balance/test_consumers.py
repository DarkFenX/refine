from fw import approx
from fw.api import FitStatsOptions, ItemStatsOptions, StatCapSrcKinds, StatsOptionCapBalance, StatTime


def test_state(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-2)
    # Action
    api_module.change_module(state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0
    # Action
    api_module.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-2)


def test_modified(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_mod_attr_id = client.mk_eve_attr()
    eve_consume_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_consume_effect_id],
        defeff_id=eve_consume_effect_id)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-2)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-1.6)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-1.6)
    # Action
    api_rig.remove()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-2)


def test_src_kind(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(default=False, consumers=True)),
        StatsOptionCapBalance(src_kinds=StatCapSrcKinds(default=True, consumers=False))]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(-2), approx(-2), 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(-2), approx(-2), 0]


def test_time_reload(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.projectile_fired,
        cat_id=consts.EveEffCat.target,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 3, eve_cycle_time_attr_id: 2500, eve_reload_attr_id: 5000, eve_capacity_attr_id: 1.5},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(attrs={eve_volume_attr_id: 0.0125})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    # Verification - for cap balance default is sim with no time (looped stats)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-1.180328)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-1.180328)
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-1.2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-1.2)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_fit_stats.cap_balance.one() == approx(-1.180328)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_ship_stats.cap_balance.one() == approx(-1.180328)
    # Sim with time just after cap was used on 1st cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_fit_stats.cap_balance.one() == approx(-3)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_ship_stats.cap_balance.one() == approx(-3)
    # Sim with time just after cap was used on 2nd cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=3))]))
    assert api_fit_stats.cap_balance.one() == approx(-2)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=3))]))
    assert api_ship_stats.cap_balance.one() == approx(-2)


def test_time_ancil_armor(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_armor_repair,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_use_attr_id: 40,
            eve_cycle_time_attr_id: 4500,
            eve_reload_attr_id: 60000,
            eve_capacity_attr_id: 0.08},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(attrs={eve_volume_attr_id: 0.01})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol(default_optional_reloads=consts.ApiOptionalReload.on_empty)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    # Verification - for cap balance default is sim with no time (looped stats), optional reload
    # setting is taken from sol
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-3.333333)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-3.333333)
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-8.888889)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-8.888889)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fit_stats.cap_balance == [approx(-8.888889), approx(-3.333333)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_ship_stats.cap_balance == [approx(-8.888889), approx(-3.333333)]
    # Sim with time within first clip - stats are the same
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=35, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=35, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [approx(-9.142857), approx(-9.142857)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=35, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=35, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [approx(-9.142857), approx(-9.142857)]
    # Sim with time in the middle of reload
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [approx(-9.090909), approx(-4.848485)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [approx(-9.090909), approx(-4.848485)]
    # Action
    api_module.change_module(charge_type_id=None)
    # Sim with time in the middle of reload - without charge stats are the same
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [approx(-9.090909), approx(-9.090909)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=66, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [approx(-9.090909), approx(-9.090909)]


def test_time_ancil_shield(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_cap_bonus_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_shield_boosting,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_use_attr_id: 1320,
            eve_cycle_time_attr_id: 5000,
            eve_reload_attr_id: 60000,
            eve_capacity_attr_id: 112},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_volume_attr_id: 12, eve_cap_bonus_attr_id: -100})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol(default_optional_reloads=consts.ApiOptionalReload.disabled)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge_id)
    # Verification - for cap balance default is sim with no time (looped stats), optional reload
    # setting is taken from sol
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-264)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-264)
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == 0
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_fit_stats.cap_balance == [approx(-264), 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=None, optional_reloads=consts.ApiOptionalReload.on_empty)),
    ]))
    assert api_ship_stats.cap_balance == [approx(-264), 0]
    # Sim with time within first clip - stats are the same
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=44, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=44, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [0, 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=44, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=44, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [0, 0]
    # Sim with time in the middle of reload
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [approx(-121.578947), 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [approx(-121.578947), 0]
    # Action
    api_module.change_module(charge_type_id=None)
    # Sim with time in the middle of reload - without charge stats are the same
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_fit_stats.cap_balance == [approx(-277.894737), approx(-277.894737)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=[
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.disabled)),
        StatsOptionCapBalance(time=StatTime.sim(time=76, optional_reloads=consts.ApiOptionalReload.on_empty))]))
    assert api_ship_stats.cap_balance == [approx(-277.894737), approx(-277.894737)]


def test_time_no_autorepeat(client, consts):
    # Some modules like ship scanners have "cannot autorepeat" set; for those, extra delay of one
    # tick/second is added between cycles
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_disallow_repeats_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_repeating_activation)
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 5, eve_cycle_time_attr_id: 1125, eve_disallow_repeats_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification - for cap balance default is sim with no time (looped stats)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-2.352941)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-2.352941)
    # Burst stats - first cycle of the module, non-reload downtime is still considered
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-2.352941)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-2.352941)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_fit_stats.cap_balance.one() == approx(-2.352941)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_ship_stats.cap_balance.one() == approx(-2.352941)
    # Sim with time just after cap was used on 1st cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_fit_stats.cap_balance.one() == approx(-5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_ship_stats.cap_balance.one() == approx(-5)
    # Sim with time during no-auto-repeat downtime
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=2))]))
    assert api_fit_stats.cap_balance.one() == approx(-2.5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=2))]))
    assert api_ship_stats.cap_balance.one() == approx(-2.5)


def test_time_reactivation_delay_every_cycle(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_disallow_repeats_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_repeating_activation)
    eve_reactivation_attr_id = client.mk_eve_attr(id_=consts.EveAttr.module_reactivation_delay)
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000,
            eve_disallow_repeats_attr_id: 1, eve_reactivation_attr_id: 45000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification - for cap balance default is sim with no time (looped stats)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-0.5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-0.5)
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-0.5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-0.5)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_fit_stats.cap_balance.one() == approx(-0.5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_ship_stats.cap_balance.one() == approx(-0.5)
    # Sim with time just after cap was used on 1st cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_fit_stats.cap_balance.one() == approx(-30)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_ship_stats.cap_balance.one() == approx(-30)
    # Sim with time in the middle of reactivation delay
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=37.5))]))
    assert api_fit_stats.cap_balance.one() == approx(-0.8)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=37.5))]))
    assert api_ship_stats.cap_balance.one() == approx(-0.8)


def test_time_reactivation_delay_on_reload(client, consts):
    # There are no modules which have reactivation delay + reload, but it is supposed to work like
    # this (e.g. cyno goes into reactivation delay on first interrupted cycle, and reload
    # interrupts)
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_reload_attr_id = client.mk_eve_attr(id_=consts.EveAttr.reload_time)
    eve_reactivation_attr_id = client.mk_eve_attr(id_=consts.EveAttr.module_reactivation_delay)
    client.mk_eve_attr(id_=consts.EveAttr.disallow_repeating_activation)
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.projectile_fired,
        cat_id=consts.EveEffCat.target,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_use_attr_id: 200, eve_cycle_time_attr_id: 10000,
            eve_capacity_attr_id: 1, eve_reload_attr_id: 10000, eve_reactivation_attr_id: 120000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_item(attrs={eve_volume_attr_id: 0.125})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    # Verification - for cap balance default is sim with no time (looped stats)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == approx(-8)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == approx(-8)
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-20)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-20)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_fit_stats.cap_balance.one() == approx(-8)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_ship_stats.cap_balance.one() == approx(-8)
    # Sim with time just after cap was used on 1st cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_fit_stats.cap_balance.one() == approx(-200)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_ship_stats.cap_balance.one() == approx(-200)
    # Sim with time just after last cycle in a clip
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=81))]))
    assert api_fit_stats.cap_balance.one() == approx(-19.753086)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=81))]))
    assert api_ship_stats.cap_balance.one() == approx(-19.753086)
    # Sim with time before 2nd clip starts
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=199))]))
    assert api_fit_stats.cap_balance.one() == approx(-8.040201)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=199))]))
    assert api_ship_stats.cap_balance.one() == approx(-8.040201)
    # Sim with time just after 1st cycle in 2nd clip
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=201))]))
    assert api_fit_stats.cap_balance.one() == approx(-8.955224)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=201))]))
    assert api_ship_stats.cap_balance.one() == approx(-8.955224)


def test_time_self_killer(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.emergency_hull_energizer,
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 12000, eve_cycle_time_attr_id: 17500},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification - for cap balance default is sim with no time (looped stats). For modules which
    # kill themselves, module cycles only once, so consumption over infinite period is 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0
    # Burst stats - first cycle of the module
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_fit_stats.cap_balance.one() == approx(-685.714286)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.burst())]))
    assert api_ship_stats.cap_balance.one() == approx(-685.714286)
    # Sim without specified time - looped stats
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=None))]))
    assert api_ship_stats.cap_balance.one() == 0
    # Sim with time just after cap was used on 1st cycle
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_fit_stats.cap_balance.one() == approx(-12000)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=1))]))
    assert api_ship_stats.cap_balance.one() == approx(-12000)
    # Sim with time just after cycle completed - there is no 2nd cycle, so use only by 1st is
    # considered
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=18))]))
    assert api_fit_stats.cap_balance.one() == approx(-666.666667)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(
        cap_balance=[StatsOptionCapBalance(time=StatTime.sim(time=18))]))
    assert api_ship_stats.cap_balance.one() == approx(-666.666667)


def test_excluded_items(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_module2_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 60, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[]),
        StatsOptionCapBalance(excluded_item_ids=[api_module1.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module2.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module1.id, api_module2.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(-8), approx(-8), approx(-6), approx(-2), 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(-8), approx(-8), approx(-6), approx(-2), 0]


def test_excluded_items_indirect(client, consts):
    # An item which changes how much cap another item uses is not a consumer itself
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_mod_attr_id = client.mk_eve_attr()
    eve_consume_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_consume_effect_id],
        defeff_id=eve_consume_effect_id)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_cycle_time_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_rig.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_rig.id, api_module.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(-2.5), approx(-2.5), 0, 0]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(-2.5), approx(-2.5), 0, 0]


def test_effect_no_discharge(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_effect_no_duration(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, discharge_attr_id=eve_use_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 15000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_attr_zero_cycle_time(client, consts):
    eve_use_attr_id = client.mk_eve_attr()
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.active,
        discharge_attr_id=eve_use_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_item(
        attrs={eve_use_attr_id: 30, eve_cycle_time_attr_id: 0},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0
