from fw.api import ValOptions


def test_fit(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.add_implant(type_id=eve_not_loaded_id)
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_fit_batch.try_fit_items(type_ids=[eve_drone_id], val_options=ValOptions())
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_kfs(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_implant(type_id=eve_not_loaded_id)
    with api_fit.batch() as api_fit_batch:
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_fit_batch.try_fit_items(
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
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.change_fit(sec_status=2.5)
        api_item = api_fit_batch.add_implant(type_id=eve_not_loaded_id)
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=['#0', '#9']))
        api_counts2 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=['#0', '#9', api_item.id]))
    # Verification
    assert api_counts1 == {}
    assert api_counts2 == {eve_drone_id: 1}


def test_fit_ignore_current_fails(client):
    eve_drone_id = client.mk_eve_drone()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.add_implant(type_id=eve_not_loaded_id)
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(not_loaded_item=True))
        api_counts2 = api_fit_batch.try_fit_items(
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
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_ship(type_id=eve_ship_id)
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True))
        api_counts2 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True),
            max_count=5)
        api_fit_batch.add_module(type_id=eve_module_id)
        api_counts3 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id],
            val_options=ValOptions(high_slot_count=True),
            max_count=5)
    # Verification - items tried by a command are gone before the next one
    assert api_counts1 == {eve_module_id: 1}
    assert api_counts2 == {eve_module_id: 3}
    assert api_counts3 == {eve_module_id: 2}
    assert len(api_fit.update().modules.high) == 1


def test_fit_states(client, consts):
    eve_grp_id = client.mk_eve_item_group()
    eve_limit_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_active)
    eve_max_drone_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_max_fighter_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_limit_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_drone_id = client.mk_eve_drone()
    eve_fighter_id = client.mk_eve_fighter()
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_fighter_attr_id: 2})
    eve_char_id = client.mk_eve_item(attrs={eve_max_drone_attr_id: 2})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_ship(type_id=eve_ship_id)
        api_fit_batch.set_character(type_id=eve_char_id)
        api_drone = api_fit_batch.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
        api_fighter = api_fit_batch.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
        api_counts1 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id, eve_drone_id, eve_fighter_id],
            val_options=ValOptions(max_group_active=True, launched_drone_count=True, launched_fighter_count=True),
            max_count=5)
        api_counts2 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id, eve_drone_id, eve_fighter_id],
            val_options=ValOptions(max_group_active=True, launched_drone_count=True, launched_fighter_count=True),
            max_count=5,
            state_add_module_max=consts.ApiModuleState.active,
            state_add_drone=consts.ApiMinionState.in_space,
            state_add_fighter=consts.ApiMinionState.in_space)
        api_counts3 = api_fit_batch.try_fit_items(
            type_ids=[eve_module_id, eve_drone_id, eve_fighter_id],
            val_options=ValOptions(max_group_active=True, launched_drone_count=True, launched_fighter_count=True),
            max_count=5,
            state_add_module_max=consts.ApiModuleState.active,
            state_add_drone=consts.ApiMinionState.in_space,
            state_add_fighter=consts.ApiMinionState.in_space,
            state_change_drone=consts.ApiMinionState.in_bay,
            state_change_fighter=consts.ApiMinionState.in_bay)
    # Verification - states changed by a command are back before the next one
    assert api_counts1 == {eve_module_id: 5, eve_drone_id: 5, eve_fighter_id: 5}
    assert api_counts2 == {eve_module_id: 1, eve_drone_id: 1, eve_fighter_id: 1}
    assert api_counts3 == {eve_module_id: 1, eve_drone_id: 2, eve_fighter_id: 2}
    assert api_drone.update().state == consts.ApiMinionState.in_space
    assert api_fighter.update().state == consts.ApiMinionState.engaging
