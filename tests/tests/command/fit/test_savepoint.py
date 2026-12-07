from fw import approx, check_no_field
from fw.api import ValOptions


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
    with api_fit.batch() as api_fit_batch:
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info3 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - a change made after a savepoint is seen until the rollback, and not after it
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info3.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_module.update().state == consts.ApiModuleState.online


def test_remove(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    eve_charge_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.online,
        charge_type_id=eve_charge_id)
    api_charge_id = api_module.update().charge.id
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module.id)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - removed item is back as it was, with its ID, state and charge
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module.id]
    api_module.update()
    assert api_module.state == consts.ApiModuleState.online
    assert api_module.charge.id == api_charge_id


def test_add(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - added item does not outlive the rollback
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(150)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module.id]


def test_sequence(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module1.id)
        api_fit_batch.remove_item(item_id=api_module2.id)
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info3 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - each savepoint starts from the state the previous rollback left
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info3.attrs[eve_affectee_attr_id].modified == approx(150)
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module1.id, api_module2.id]


def test_nested(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module2.id)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info3 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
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
    with api_fit.batch() as api_fit_batch:
        api_module2 = api_fit_batch.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module1.id)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_fit_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - changes made before a savepoint and after its rollback are kept
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module1.id, api_module2.id]
    assert api_module1.update().state == consts.ApiModuleState.offline
    assert api_module2.update().state == consts.ApiModuleState.online


def test_reads(client, consts):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_implant = api_fit_batch.add_implant(type_id=eve_not_loaded_id)
        api_fit_info1 = api_fit_batch.get_fit_info(fit_mode=consts.ApiFitInfoMode.full)
        api_implant_info = api_fit_batch.get_item_info(item_id=api_implant.id)
        api_val1 = api_fit_batch.validate_fit(options=ValOptions(not_loaded_item=True))
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_fit_batch.rollback()
        api_fit_info2 = api_fit_batch.get_fit_info(fit_mode=consts.ApiFitInfoMode.full)
        api_val2 = api_fit_batch.validate_fit(options=ValOptions(not_loaded_item=True))
        api_counts2 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
    # Verification - every kind of read sees the change, and keeps its result after the rollback
    assert api_fit_info1.implants.keys() == {api_implant_info.id}
    assert api_val1.passed is False
    assert api_counts1 == {}
    with check_no_field():
        api_fit_info2.implants  # ruff:ignore[useless-expression]
    assert api_val2.passed is True
    assert api_counts2 == {eve_drone_id: 1}


def test_backref_into_savepoint(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_module = api_fit_batch.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
    # Verification - commands after a savepoint can refer to items added after it
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(100)


def test_backref_from_savepoint(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    with api_fit.batch() as api_fit_batch:
        api_module = api_fit_batch.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info1 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        api_fit_batch.rollback()
        api_ship_info2 = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
    # Verification - commands after a savepoint can refer to items added before it, and such items
    # can be referred to after the rollback too
    assert api_ship_info1.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_ship_info2.attrs[eve_affectee_attr_id].modified == approx(125)
    assert api_module.update().state == consts.ApiModuleState.online


def test_backref_rolled_back_error(client):
    eve_module_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification - IDs are given out again after a rollback, so results of rolled back
    # commands are not available for references
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_module = api_fit_batch.add_module(type_id=eve_module_id)
        api_fit_batch.rollback()
        api_fit_batch.get_item_info(item_id=api_module.id)


def test_backref_rolled_back_error_charge(client):
    eve_module_id = client.mk_eve_item()
    eve_charge_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_module = api_fit_batch.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
        api_fit_batch.rollback()
        api_fit_batch.get_item_info(item_id=api_module.charge.id)


def test_backref_rolled_back_error_no_data(client):
    eve_module_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Action & verification - result of a rolled back control command is replaced even when it
    # has no IDs to refer to
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 was rolled back',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module.id)
        api_fit_batch.rollback()
        api_fit_batch.get_item_info(item_id='#1')


def test_backref_rolled_back_error_read(client):
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification - results of read commands stay as they are
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #1 exists, but does not have item ID info',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.get_fit_info()
        api_fit_batch.rollback()
        api_fit_batch.get_item_info(item_id='#1')


def test_backref_rolled_back_skipped(client):
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant1 = api_fit.add_implant(type_id=eve_not_loaded_id)
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.savepoint()
        api_implant2 = api_fit_batch.add_implant(type_id=eve_not_loaded_id)
        api_fit_batch.rollback()
        api_val = api_fit_batch.validate_fit(
            options=ValOptions(not_loaded_item=[api_implant2.id, api_implant1.id]))
    # Verification - a reference to a rolled back command in a list is skipped like any other
    # reference which can't be resolved, the rest of the list is used
    assert api_val.passed is True


def test_error_no_savepoint(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Action & verification
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-001',
            'message': 'there is no savepoint to roll back to',
            'cmd_index': 1,
    }) as api_fit_batch:
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_fit_batch.rollback()
    # Verification - changes of the failed batch are not kept
    assert api_module.update().state == consts.ApiModuleState.online


def test_error_no_savepoint_after_rollback(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Action & verification - a rollback closes its savepoint
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-001',
            'message': 'there is no savepoint to roll back to',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_fit_batch.rollback()
        api_fit_batch.rollback()
    # Verification
    assert api_module.update().state == consts.ApiModuleState.online


def test_error_savepoint_limit(client, consts):
    eve_affectee_attr_id, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    with api_fit.batch() as api_fit_batch:
        for _ in range(16):
            api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
        api_ship_info = api_fit_batch.get_item_info(item_id=api_ship.id, item_mode=consts.ApiItemInfoMode.full)
        for _ in range(16):
            api_fit_batch.rollback()
    # Verification - 16 savepoints can be open at once
    assert api_ship_info.attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_module.update().state == consts.ApiModuleState.online
    # Action & verification
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-002',
            'message': 'more than 16 savepoints are open',
            'cmd_index': 16,
    }) as api_fit_batch:
        for _ in range(17):
            api_fit_batch.savepoint()
        for _ in range(17):
            api_fit_batch.rollback()


def test_error_no_rollback(client, consts):
    _, eve_ship_id, eve_module_id = make_eve_items(client=client, consts=consts)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Action & verification - error points at the savepoint
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 1,
    }) as api_fit_batch:
        api_fit_batch.get_fit_info()
        api_fit_batch.savepoint()
        api_fit_batch.change_module(item_id=api_module.id, state=consts.ApiModuleState.offline)
    # Verification
    assert api_module.update().state == consts.ApiModuleState.online


def test_error_no_rollback_nested(client):
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification - with the inner savepoint rolled back, it is the outer one
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 0,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.savepoint()
        api_fit_batch.rollback()
    # Action & verification - with none rolled back, it is the inner one
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'TXN-003',
            'message': 'savepoint is not rolled back',
            'cmd_index': 1,
    }) as api_fit_batch:
        api_fit_batch.savepoint()
        api_fit_batch.savepoint()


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
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'ITM-001',
            'message': f'failed to change module: item {api_module2.id} not found',
            'cmd_index': 3,
    }) as api_fit_batch:
        api_fit_batch.change_module(item_id=api_module1.id, state=consts.ApiModuleState.offline)
        api_fit_batch.savepoint()
        api_fit_batch.remove_item(item_id=api_module1.id)
        api_fit_batch.change_module(item_id=api_module2.id, state=consts.ApiModuleState.offline)
        api_fit_batch.rollback()
    # Verification - a command which fails after a savepoint fails the whole batch, with the
    # changes made before the savepoint
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_module1.id]
    assert api_module1.update().state == consts.ApiModuleState.online
