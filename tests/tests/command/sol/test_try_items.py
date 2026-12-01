from fw.api import ValOptions


def test_fit(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=eve_not_loaded_id)
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions())
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_backref(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    with api_sol.batch() as api_sol_batch:
        api_fit = api_sol_batch.create_fit()
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=eve_not_loaded_id)
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions())
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_backref_error_range(client):
    eve_drone_id = client.mk_eve_drone()
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #2 does not have results recorded',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.create_fit()
        api_sol_batch.try_fit_items(fit_id='#2', type_ids=[eve_drone_id])


def test_fit_backref_error_kind(client):
    eve_drone_id = client.mk_eve_drone()
    client.create_sources()
    api_sol = client.create_sol()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'BRF-001',
            'message': 'referenced command #0 exists, but does not have fit ID info',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.create_fleet()
        api_sol_batch.try_fit_items(fit_id='#0', type_ids=[eve_drone_id])


def test_fit_error_not_found(client):
    eve_drone_id = client.mk_eve_drone()
    client.create_sources()
    api_sol = client.create_sol()
    api_other_fit = api_sol.create_fit()
    api_other_fit.remove()
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'FIT-001',
            'message': f'fit {api_other_fit.id} not found',
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.create_fit()
        api_sol_batch.try_fit_items(fit_id=api_other_fit.id, type_ids=[eve_drone_id])


def test_fit_kfs(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_implant(type_id=eve_not_loaded_id)
    with api_sol.batch() as api_sol_batch:
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=[api_item.id]))
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_kfs_backref(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    with api_sol.batch() as api_sol_batch:
        api_fit = api_sol_batch.create_fit()
        api_item = api_sol_batch.add_implant(fit_id=api_fit.id, type_id=eve_not_loaded_id)
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=['#0', '#5']))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=['#0', '#5', api_item.id]))
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_ignore_current_fails(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=eve_not_loaded_id)
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True),
            ignore_current_fails=True)
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_max_count(client, consts):
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hi_slots)
    eve_module_id = client.mk_eve_module(rack=consts.Rack.high)
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 3})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.set_ship(fit_id=api_fit.id, type_id=eve_ship_id)
        api_counts1 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True))
        api_counts2 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True),
            max_count=5)
        api_sol_batch.add_module(fit_id=api_fit.id, type_id=eve_module_id)
        api_counts3 = api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True),
            max_count=5)
    # Verification - items tried by a command are gone before the next one
    assert api_counts1 == {eve_module_id: 1}
    assert api_counts2 == {eve_module_id: 3}
    assert api_counts3 == {eve_module_id: 2}
    assert len(api_fit.update().modules.high) == 1
