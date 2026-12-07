from fw import approx, check_no_field


def make_eve_items(*, client, consts) -> tuple[int, int, int]:
    # Ship with affectee attribute value of 100, and a module which adds 25 to it while it is online
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_affector_attr_id: 25}, eff_ids=[eve_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    return eve_affectee_attr_id, eve_ship_id, eve_module_id


def test_change(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_sol.batch() as api_sol_batch:
        api_ship_info1 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info2 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
        api_ship_info3 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - a change made after a savepoint is seen until the rollback, and not after it
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info3.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_module.update().state == consts.ApiModuleState.online


def test_add_entities(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_fit = api_sol_batch.create_fit()
        api_sol_batch.create_fleet(fit_ids=[api_fit.id])
        api_ship = api_sol_batch.set_ship(fit_id=api_fit.id, type_id=eve_ship_id)
        api_sol_batch.add_module(fit_id=api_fit.id, type_id=eve_module_id, state=consts.ApiModuleState.online)
        api_ship_info = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_info1 = api_sol_batch.get_sol_info(
            sol_mode=consts.ApiSolInfoMode.full,
            fleet_mode=consts.ApiFleetInfoMode.id,
            fit_mode=consts.ApiFitInfoMode.id)
        api_sol_batch.rollback()
        api_sol_info2 = api_sol_batch.get_sol_info(
            sol_mode=consts.ApiSolInfoMode.full,
            fleet_mode=consts.ApiFleetInfoMode.id,
            fit_mode=consts.ApiFitInfoMode.id)
    # Verification - fleets and fits added after a savepoint do not outlive the rollback
    assert api_ship_info.attrs[eve_affectee_attr_id].modified == approx(125)
    assert len(api_sol_info1.fleets) == 1
    assert len(api_sol_info1.fits) == 1
    with check_no_field():
        api_sol_info2.fleets  # ruff:ignore[useless-expression]
    with check_no_field():
        api_sol_info2.fits  # ruff:ignore[useless-expression]
    api_sol.update()
    with check_no_field():
        api_sol.fleets  # ruff:ignore[useless-expression]
    with check_no_field():
        api_sol.fits  # ruff:ignore[useless-expression]


def test_remove_entities(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fleet = api_sol.create_fleet()
    api_fit = api_sol.create_fit(fleet_id=api_fleet.id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.remove_fit(fit_id=api_fit.id)
        api_sol_batch.remove_fleet(fleet_id=api_fleet.id)
        api_sol_info = api_sol_batch.get_sol_info(
            sol_mode=consts.ApiSolInfoMode.full,
            fleet_mode=consts.ApiFleetInfoMode.id,
            fit_mode=consts.ApiFitInfoMode.id)
        api_sol_batch.rollback()
        api_ship_info = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - removed fleet and fit are back with their IDs, the fit in the fleet and with
    # its items
    with check_no_field():
        api_sol_info.fleets  # ruff:ignore[useless-expression]
    with check_no_field():
        api_sol_info.fits  # ruff:ignore[useless-expression]
    assert api_ship_info.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_fleet.update().fits.keys() == {api_fit.id}
    api_fit.update()
    assert api_fit.fleet_id == api_fleet.id
    assert api_fit.ship.id == api_ship.id
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module.id]
    assert api_module.update().state == consts.ApiModuleState.online


def test_nested(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_sol_batch.savepoint()
        api_sol_batch.remove_item(item_id=api_module2.id)
        api_ship_info1 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
        api_ship_info2 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
        api_ship_info3 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - a rollback returns to the latest savepoint which is still open
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info3.attrs[eve_affectee_attr_id].modified == approx(150)
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.online


def test_changes_around(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_sol.batch() as api_sol_batch:
        api_module2 = api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=eve_module_id,
            state=consts.ApiModuleState.online)
        api_sol_batch.savepoint()
        api_sol_batch.remove_item(item_id=api_module1.id)
        api_ship_info1 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_sol_batch.rollback()
        api_sol_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_ship_info2 = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - changes made before a savepoint and after its rollback are kept
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module1.id, api_module2.id]
    assert api_module1.update().state == consts.ApiModuleState.offline
    assert api_module2.update().state == consts.ApiModuleState.online


def test_backref_rolled_back_error_fleet(client):
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification - IDs are given out again after a rollback, so results of rolled back
    # commands are not available for references
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_sol_batch:
        api_sol_batch.savepoint()
        api_fleet = api_sol_batch.create_fleet()
        api_sol_batch.rollback()
        api_sol_batch.get_fleet_info(fleet_id=api_fleet.id)


def test_backref_rolled_back_error_fit(client):
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_sol_batch:
        api_sol_batch.savepoint()
        api_fit = api_sol_batch.create_fit()
        api_sol_batch.rollback()
        api_sol_batch.get_fit_info(fit_id=api_fit.id)


def test_backref_rolled_back_error_item(client):
    eve_module_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_sol_batch:
        api_sol_batch.savepoint()
        api_module = api_sol_batch.add_module(fit_id=api_fit.id, type_id=eve_module_id)
        api_sol_batch.rollback()
        api_sol_batch.get_item_info(item_id=api_module.id)


def test_error_no_savepoint(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'TXN-001',
            'message': 'there is no savepoint to roll back to',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_sol_batch.rollback()
    # Verification - changes of the failed batch are not kept
    assert api_module.update().state == consts.ApiModuleState.online


def test_error_savepoint_limit(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_sol.batch() as api_sol_batch:
        for _ in range(16):
            api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info = api_sol_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        for _ in range(16):
            api_sol_batch.rollback()
    # Verification - 16 savepoints can be open at once
    assert api_ship_info.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_module.update().state == consts.ApiModuleState.online
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'TXN-002',
            'message': 'more than 16 savepoints are open',
            'cmd_index': 16,
    }) as api_sol_batch:
        for _ in range(17):
            api_sol_batch.savepoint()
        for _ in range(17):
            api_sol_batch.rollback()


def test_error_no_rollback(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Action & verification - error points at the savepoint
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.get_sol_info()
        api_sol_batch.savepoint()
        api_sol_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
    # Verification
    assert api_module.update().state == consts.ApiModuleState.online


def test_error_no_rollback_nested(client):
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification - with the inner savepoint rolled back, it is the outer one
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 0,
    }) as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.savepoint()
        api_sol_batch.rollback()
    # Action & verification - with none rolled back, it is the inner one
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.savepoint()
        api_sol_batch.savepoint()


def test_error_after_savepoint(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2.remove()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'ITM-001',
            'message': f'failed to change module: item {api_module2.id} not found',
            'cmd_index': 3,
    }) as api_sol_batch:
        api_sol_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_sol_batch.savepoint()
        api_sol_batch.remove_item(item_id=api_module1.id)
        api_sol_batch.change_module(item_id=api_module2.id, state=consts.ApiModuleState.offline)
        api_sol_batch.rollback()
    # Verification - a command which fails after a savepoint fails the whole batch, with the
    # changes made before the savepoint
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module1.id]
    assert api_module1.update().state == consts.ApiModuleState.online
