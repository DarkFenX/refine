import typing

from fw import approx
from fw.api import FitStatsOptions, FleetStatsOptions, ItemStatsOptions

if typing.TYPE_CHECKING:
    from fw.request import Request


def test_error_body_malformed(client):

    def hook_req(req: Request):
        data = req.get_json()
        data['state_change_module'] = 'random'
        req.set_json(data=data)

    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification
    api_sol.get_stats(
        fit_options=FitStatsOptions(mass=True),
        hook_req=hook_req,
        status_code=400,
        json_predicate={'code': 'JSN-001', 'message': 're:.+'})
    api_sol.get_stats(
        fit_options=FitStatsOptions(mass=True),
        state_change_module=[('random', [])],
        status_code=400,
        json_predicate={'code': 'JSN-001', 'message': 're:.+'})


def test_sol(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module1_id = client.mk_eve_item(attrs={eve_mod_attr_id: 10}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_module3_id = client.mk_eve_item(attrs={eve_mod_attr_id: 40}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fleet1 = api_sol.create_fleet()
    api_fleet2 = api_sol.create_fleet()
    api_fit1 = api_sol.create_fit(fleet_id=api_fleet1.id)
    api_ship1 = api_fit1.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit1.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_fit2 = api_sol.create_fit(fleet_id=api_fleet2.id)
    api_ship2 = api_fit2.set_ship(type_id=eve_ship_id)
    api_module2 = api_fit2.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_fit3 = api_sol.create_fit()
    api_ship3 = api_fit3.set_ship(type_id=eve_ship_id)
    api_module3 = api_fit3.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.offline)
    # Verification
    api_stats = api_sol.get_stats(
        fleet_options=FleetStatsOptions(mass=True),
        fit_options=FitStatsOptions(mass=True),
        item_options=(ItemStatsOptions(), [(ItemStatsOptions(mass=True), [api_ship1.id, api_ship2.id, api_ship3.id])]))
    assert api_stats.fleets[api_fleet1.id].mass.one() == approx(110)
    assert api_stats.fleets[api_fleet2.id].mass.one() == approx(120)
    assert api_stats.fits[api_fit1.id].mass.one() == approx(110)
    assert api_stats.fits[api_fit2.id].mass.one() == approx(120)
    assert api_stats.fits[api_fit3.id].mass.one() == approx(100)
    assert api_stats.items[api_ship1.id].mass.one() == approx(110)
    assert api_stats.items[api_ship2.id].mass.one() == approx(120)
    assert api_stats.items[api_ship3.id].mass.one() == approx(100)
    # Verification - modules of any fit are switched while stats are calculated, and stats of
    # fleets, fits and items all see it
    api_stats = api_sol.get_stats(
        fleet_options=FleetStatsOptions(mass=True),
        fit_options=FitStatsOptions(mass=True),
        item_options=(ItemStatsOptions(), [(ItemStatsOptions(mass=True), [api_ship1.id, api_ship2.id, api_ship3.id])]),
        state_change_module=[
            (consts.ApiModuleState.offline, [api_module1.id]),
            (consts.ApiModuleState.online, [api_module3.id])])
    assert api_stats.fleets[api_fleet1.id].mass.one() == approx(100)
    assert api_stats.fleets[api_fleet2.id].mass.one() == approx(120)
    assert api_stats.fits[api_fit1.id].mass.one() == approx(100)
    assert api_stats.fits[api_fit2.id].mass.one() == approx(120)
    assert api_stats.fits[api_fit3.id].mass.one() == approx(140)
    assert api_stats.items[api_ship1.id].mass.one() == approx(100)
    assert api_stats.items[api_ship2.id].mass.one() == approx(120)
    assert api_stats.items[api_ship3.id].mass.one() == approx(140)
    # Verification - modules have their states back after the request
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.online
    assert api_module3.update().state == consts.ApiModuleState.offline
    api_stats = api_sol.get_stats(fit_options=FitStatsOptions(mass=True))
    assert api_stats.fits[api_fit1.id].mass.one() == approx(110)
    assert api_stats.fits[api_fit2.id].mass.one() == approx(120)
    assert api_stats.fits[api_fit3.id].mass.one() == approx(100)


def test_sol_other_ids(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_mod_attr_id: 25}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_other_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_other_module.remove()
    # Verification - an item which is not a module and an ID no item has are ignored
    api_stats = api_sol.get_stats(
        fit_options=FitStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.offline, [api_ship.id, api_other_module.id])])
    assert api_stats.fits[api_fit.id].mass.one() == approx(125)
    assert api_module.update().state == consts.ApiModuleState.online


def test_fleet(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module1_id = client.mk_eve_item(attrs={eve_mod_attr_id: 10}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fleet = api_sol.create_fleet()
    api_fit1 = api_sol.create_fit(fleet_id=api_fleet.id)
    api_fit1.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit1.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_fit2 = api_sol.create_fit(fleet_id=api_fleet.id)
    api_fit2.set_ship(type_id=eve_ship_id)
    api_module2 = api_fit2.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.offline)
    # Verification
    api_stats = api_fleet.get_stats(options=FleetStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(210)
    # Verification - modules of fits of the fleet are switched while stats are calculated
    api_stats = api_fleet.get_stats(
        options=FleetStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.offline, [api_module1.id])])
    assert api_stats.mass.one() == approx(200)
    api_stats = api_fleet.get_stats(
        options=FleetStatsOptions(mass=True),
        state_change_module=[
            (consts.ApiModuleState.offline, [api_module1.id]),
            (consts.ApiModuleState.online, [api_module2.id])])
    assert api_stats.mass.one() == approx(220)
    # Verification - modules have their states back after every request
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.offline
    api_stats = api_fleet.get_stats(options=FleetStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(210)


def test_fleet_other_ids(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_mod_attr_id: 25}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fleet1 = api_sol.create_fleet()
    api_fleet2 = api_sol.create_fleet()
    api_fit1 = api_sol.create_fit(fleet_id=api_fleet1.id)
    api_ship1 = api_fit1.set_ship(type_id=eve_ship_id)
    api_fit1.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_fit2 = api_sol.create_fit(fleet_id=api_fleet2.id)
    api_fit2.set_ship(type_id=eve_ship_id)
    api_module2 = api_fit2.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_fit3 = api_sol.create_fit()
    api_fit3.set_ship(type_id=eve_ship_id)
    api_module3 = api_fit3.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification - modules of a fit of another fleet and of a fit without a fleet, and an item
    # which is not a module are ignored
    api_stats = api_fleet1.get_stats(
        options=FleetStatsOptions(mass=True),
        state_change_module=[(
            consts.ApiModuleState.offline,
            [api_module2.id, api_module3.id, api_ship1.id])])
    assert api_stats.mass.one() == approx(125)
    assert api_module2.update().state == consts.ApiModuleState.online
    assert api_module3.update().state == consts.ApiModuleState.online
    api_stats = api_fleet2.get_stats(options=FleetStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(125)


def test_fit(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_online_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_mod_active_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mod])
    eve_online_module_id = client.mk_eve_item(
        attrs={eve_mod_attr_id: 25},
        eff_ids=[eve_mod_online_effect_id, eve_online_effect_id])
    eve_active_module_id = client.mk_eve_item(
        attrs={eve_mod_attr_id: 25},
        eff_ids=[eve_mod_active_effect_id],
        defeff_id=eve_mod_active_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_online_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_active_module_id, state=consts.ApiModuleState.active)
    api_module3 = api_fit.add_module(type_id=eve_online_module_id, state=consts.ApiModuleState.offline)
    # Verification
    api_stats = api_fit.get_stats(options=FitStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(150)
    # Verification - modules are switched to a lower state while stats are calculated
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.offline, [api_module1.id])])
    assert api_stats.mass.one() == approx(125)
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.online, [api_module2.id])])
    assert api_stats.mass.one() == approx(125)
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.disabled, [api_module1.id, api_module2.id])])
    assert api_stats.mass.one() == approx(100)
    # Verification - and to a higher one
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[(consts.ApiModuleState.online, [api_module3.id])])
    assert api_stats.mass.one() == approx(175)
    # Verification - modules have their states back after every request
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.active
    assert api_module3.update().state == consts.ApiModuleState.offline
    api_stats = api_fit.get_stats(options=FitStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(150)


def test_fit_groups(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module1_id = client.mk_eve_item(attrs={eve_mod_attr_id: 10}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_mod_attr_id: 20}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_module3_id = client.mk_eve_item(attrs={eve_mod_attr_id: 40}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_module3 = api_fit.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.offline)
    # Verification
    api_stats = api_fit.get_stats(options=FitStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(130)
    # Verification - a request can switch different modules to different states
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[
            (consts.ApiModuleState.offline, [api_module1.id]),
            (consts.ApiModuleState.online, [api_module3.id])])
    assert api_stats.mass.one() == approx(160)
    # Verification - when a module is met more than once, the last state is used for it
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[
            (consts.ApiModuleState.offline, [api_module1.id, api_module2.id]),
            (consts.ApiModuleState.online, [api_module2.id])])
    assert api_stats.mass.one() == approx(120)
    api_stats = api_fit.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[
            (consts.ApiModuleState.online, [api_module3.id]),
            (consts.ApiModuleState.offline, [api_module3.id])])
    assert api_stats.mass.one() == approx(130)
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.online
    assert api_module3.update().state == consts.ApiModuleState.offline


def test_fit_other_ids(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_mod_attr_id: 25}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_ship1 = api_fit1.set_ship(type_id=eve_ship_id)
    api_fit1.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_fit2 = api_sol.create_fit()
    api_fit2.set_ship(type_id=eve_ship_id)
    api_module2 = api_fit2.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_other_module = api_fit1.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_other_module.remove()
    # Verification - a module of another fit, an item which is not a module and an ID no item has
    # are ignored
    api_stats = api_fit1.get_stats(
        options=FitStatsOptions(mass=True),
        state_change_module=[(
            consts.ApiModuleState.offline,
            [api_module2.id, api_ship1.id, api_other_module.id])])
    assert api_stats.mass.one() == approx(125)
    assert api_module2.update().state == consts.ApiModuleState.online
    api_stats = api_fit2.get_stats(options=FitStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(125)


def test_batch_rollback(client, consts):
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_mod_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_mod_attr_id: 25}, eff_ids=[eve_mod_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fleet = api_sol.create_fleet()
    api_fit = api_sol.create_fit(fleet_id=api_fleet.id)
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_other_fleet = api_sol.create_fleet()
    api_other_fleet.remove()
    # Action & verification - a batch fails after stats commands which switched the module
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'FLT-001',
            'message': f'failed to remove fleet: fleet {api_other_fleet.id} not found',
    }) as api_sol_batch:
        api_sol_batch.get_sol_stats(
            fit_options=FitStatsOptions(mass=True),
            state_change_module=[(consts.ApiModuleState.offline, [api_module.id])])
        api_sol_batch.get_fleet_stats(
            fleet_id=api_fleet.id,
            fleet_options=FleetStatsOptions(mass=True),
            state_change_module=[(consts.ApiModuleState.disabled, [api_module.id])])
        api_sol_batch.get_fit_stats(
            fit_id=api_fit.id,
            fit_options=FitStatsOptions(mass=True),
            state_change_module=[(consts.ApiModuleState.overload, [api_module.id])])
        api_sol_batch.remove_fleet(fleet_id=api_other_fleet.id)
    assert api_module.update().state == consts.ApiModuleState.online
    api_stats = api_fit.get_stats(options=FitStatsOptions(mass=True))
    assert api_stats.mass.one() == approx(125)
