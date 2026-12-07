from fw import approx, check_no_field
from fw.api import FitStatsOptions, ItemStatsOptions, StatsOptionCapBalance


def test_no_cap_changes(client, consts):
    eve_ship_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_ship_id = client.mk_eve_ship(attrs={eve_ship_amount_attr_id: 500})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance.one() == 0
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance.one() == 0


def test_ship_absent(client, consts):
    eve_nosf_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_transfer_amount)
    eve_override_attr_id = client.mk_eve_attr(id_=consts.EveAttr.nos_override)
    eve_use_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_nosf_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.energy_nosf_falloff,
        cat_id=consts.EveEffCat.target,
        discharge_attr_id=eve_use_amount_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_nosf_id = client.mk_eve_item(
        attrs={eve_nosf_amount_attr_id: 120, eve_cycle_time_attr_id: 10000, eve_override_attr_id: 0},
        eff_ids=[eve_nosf_effect_id],
        defeff_id=eve_nosf_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_nosf_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance is None


def test_ship_not_loaded(client, consts):
    eve_nosf_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_transfer_amount)
    eve_override_attr_id = client.mk_eve_attr(id_=consts.EveAttr.nos_override)
    eve_use_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_nosf_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.energy_nosf_falloff,
        cat_id=consts.EveEffCat.target,
        discharge_attr_id=eve_use_amount_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_nosf_id = client.mk_eve_item(
        attrs={eve_nosf_amount_attr_id: 120, eve_cycle_time_attr_id: 10000, eve_override_attr_id: 0},
        eff_ids=[eve_nosf_effect_id],
        defeff_id=eve_nosf_effect_id)
    eve_ship_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_nosf_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=True))
    assert api_fit_stats.cap_balance is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_ship_stats.cap_balance is None


def test_incorrect_item_kind(client, consts):
    eve_ship_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_nosf_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_transfer_amount)
    eve_override_attr_id = client.mk_eve_attr(id_=consts.EveAttr.nos_override)
    eve_use_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_nosf_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.energy_nosf_falloff,
        cat_id=consts.EveEffCat.target,
        discharge_attr_id=eve_use_amount_attr_id,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_nosf_id = client.mk_eve_item(
        attrs={eve_nosf_amount_attr_id: 120, eve_cycle_time_attr_id: 10000, eve_override_attr_id: 0},
        eff_ids=[eve_nosf_effect_id],
        defeff_id=eve_nosf_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_ship_amount_attr_id: 500})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_char = api_fit.set_character(type_id=eve_ship_id)
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_nosf_id, state=consts.ApiModuleState.active)
    # Verification
    api_char_stats = api_char.get_stats(options=ItemStatsOptions(cap_balance=True))
    assert api_char_stats.cap_balance is None


def test_not_requested(client, consts):
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 518.76, eve_regen_attr_id: 233437.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=False))
    with check_no_field():
        api_fit_stats.cap_balance  # ruff:ignore[useless-expression]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=False))
    with check_no_field():
        api_ship_stats.cap_balance  # ruff:ignore[useless-expression]


def test_excluded_items_charge(client, consts):
    # Charge is a separate item, excluding its module does not exclude it
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_amount_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_amount_effect_id = client.mk_eve_effect(mod_info=[eve_amount_mod])
    eve_regen_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_regen_attr_id)
    eve_regen_effect_id = client.mk_eve_effect(mod_info=[eve_regen_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_regen_effect_id])
    eve_charge_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_amount_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 1000, eve_regen_attr_id: 100000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_module.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module.charge.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module.id, api_module.charge.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(37.5), approx(30), approx(31.25), approx(25)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(37.5), approx(30), approx(31.25), approx(25)]


def test_excluded_items_autocharge(client, consts):
    # Autocharge is a separate item, excluding its parent does not exclude it
    eve_amount_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_capacity)
    eve_regen_attr_id = client.mk_eve_attr(id_=consts.EveAttr.recharge_rate)
    eve_autocharge_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_abil_launch_bomb_type)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_autocharge_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_autocharge,
        cat_id=consts.EveEffCat.active)
    eve_amount_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_amount_attr_id)
    eve_amount_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_amount_mod])
    eve_regen_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_regen_attr_id)
    eve_regen_effect_id = client.mk_eve_effect(mod_info=[eve_regen_mod])
    eve_charge_id = client.mk_eve_item(
        attrs={eve_mod_attr_id: 20},
        eff_ids=[eve_amount_effect_id],
        defeff_id=eve_amount_effect_id)
    eve_fighter_id = client.mk_eve_fighter(
        attrs={eve_autocharge_attr_id: eve_charge_id, eve_mod_attr_id: -20},
        eff_ids=[eve_autocharge_effect_id, eve_regen_effect_id],
        defeff_id=eve_autocharge_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_amount_attr_id: 1000, eve_regen_attr_id: 100000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_autocharge = api_fighter.autocharges[eve_autocharge_effect_id]
    # Verification
    api_options = [
        StatsOptionCapBalance(),
        StatsOptionCapBalance(excluded_item_ids=[api_fighter.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_autocharge.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_fighter.id, api_autocharge.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(37.5), approx(30), approx(31.25), approx(25)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(37.5), approx(30), approx(31.25), approx(25)]


def test_excluded_items_unknown_ids(client, consts):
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
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_other_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_other_module.remove()
    # Verification - IDs which lead to no item are skipped, they do not fail the option and do not
    # prevent other IDs from being applied
    api_options = [
        StatsOptionCapBalance(excluded_item_ids=[api_other_module.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_other_module.id, api_module1.id]),
        StatsOptionCapBalance(excluded_item_ids=[api_module1.id, api_module1.id])]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(cap_balance=api_options))
    assert api_fit_stats.cap_balance == [approx(-4), approx(-2), approx(-2)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(cap_balance=api_options))
    assert api_ship_stats.cap_balance == [approx(-4), approx(-2), approx(-2)]


def test_excluded_items_backref_sol(client, consts):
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
    with api_sol.batch() as api_sol_batch:
        api_fit = api_sol_batch.create_fit()
        api_ship = api_sol_batch.set_ship(fit_id=api_fit.id, type_id=eve_ship_id)
        api_module1 = api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=eve_module1_id,
            state=consts.ApiModuleState.active)
        api_module2 = api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=eve_module2_id,
            state=consts.ApiModuleState.active)
        api_options = [
            StatsOptionCapBalance(),
            StatsOptionCapBalance(excluded_item_ids=[api_module1.id]),
            StatsOptionCapBalance(excluded_item_ids=['#0', api_module1.id]),
            StatsOptionCapBalance(excluded_item_ids=['#10', api_module2.id])]
        api_fit_stats = api_sol_batch.get_fit_stats(
            fit_id=api_fit.id,
            fit_options=FitStatsOptions(cap_balance=api_options))
        api_ship_stats = api_sol_batch.get_item_stats(
            item_id=api_ship.id,
            item_options=ItemStatsOptions(cap_balance=api_options))
    # Verification - backreferences which lead to no item are skipped, they do not fail the option
    # and do not prevent other IDs from being applied
    assert api_fit_stats.fit.cap_balance == [approx(-8), approx(-6), approx(-6), approx(-2)]
    assert api_ship_stats.item.cap_balance == [approx(-8), approx(-6), approx(-6), approx(-2)]


def test_excluded_items_backref_fit(client, consts):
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
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.change_fit(sec_status=2.5)
        api_ship = api_fit_batch.set_ship(type_id=eve_ship_id)
        api_module1 = api_fit_batch.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.active)
        api_module2 = api_fit_batch.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
        api_options = [
            StatsOptionCapBalance(),
            StatsOptionCapBalance(excluded_item_ids=[api_module1.id]),
            StatsOptionCapBalance(excluded_item_ids=['#0', api_module1.id]),
            StatsOptionCapBalance(excluded_item_ids=['#10', api_module2.id])]
        api_fit_stats = api_fit_batch.get_fit_stats(fit_options=FitStatsOptions(cap_balance=api_options))
        api_ship_stats = api_fit_batch.get_item_stats(
            item_id=api_ship.id,
            item_options=ItemStatsOptions(cap_balance=api_options))
    # Verification - backreferences which lead to no item are skipped, they do not fail the option
    # and do not prevent other IDs from being applied
    assert api_fit_stats.fit.cap_balance == [approx(-8), approx(-6), approx(-6), approx(-2)]
    assert api_ship_stats.item.cap_balance == [approx(-8), approx(-6), approx(-6), approx(-2)]
