from fw.api import ValOptions


def test_add_module_max_below_online(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    eve_module_id = client.mk_eve_module(attrs={eve_use_attr_id: 50})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification - by default modules are tried at most online, where they use CPU
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(cpu_optimistic=True),
        max_count=5)
    assert api_counts == {eve_module_id: 2}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(cpu_optimistic=True),
        max_count=5,
        state_add_module_max=consts.ApiModuleState.online)
    assert api_counts == {eve_module_id: 2}
    # Verification - modules which are tried below online use no CPU
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(cpu_optimistic=True),
        max_count=5,
        state_add_module_max=consts.ApiModuleState.offline)
    assert api_counts == {eve_module_id: 5}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(cpu_optimistic=True),
        max_count=5,
        state_add_module_max=consts.ApiModuleState.disabled)
    assert api_counts == {eve_module_id: 5}


def test_add_module_max_above_online(client, consts):
    eve_grp_id = client.mk_eve_item_group()
    eve_limit_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_active)
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_limit_attr_id: 2},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification - by default modules are tried at most online, where they are not limited
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(max_group_active=True),
        max_count=5)
    assert api_counts == {eve_module_id: 5}
    # Verification - modules are tried active
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(max_group_active=True),
        max_count=5,
        state_add_module_max=consts.ApiModuleState.active)
    assert api_counts == {eve_module_id: 2}


def test_add_module_max_overload(client, consts):
    eve_attr_id = client.mk_eve_attr(id_=consts.EveAttr.required_thermodynamics_skill)
    eve_active_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active)
    eve_overload_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.overload)
    eve_module_id = client.mk_eve_module(
        attrs={eve_attr_id: 5},
        eff_ids=[eve_active_effect_id, eve_overload_effect_id],
        defeff_id=eve_active_effect_id)
    eve_skill_id = client.mk_eve_item(id_=consts.EveItem.thermodynamics)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=0)
    # Verification - only overloaded modules need the skill
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(overload_skill=True),
        state_add_module_max=consts.ApiModuleState.active)
    assert api_counts == {eve_module_id: 1}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(overload_skill=True),
        state_add_module_max=consts.ApiModuleState.overload)
    assert api_counts == {}


def test_add_module_max_type_state(client, consts):
    eve_grp_id = client.mk_eve_item_group()
    eve_limit_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_active)
    eve_slot_effect_id = client.mk_eve_effect(id_=consts.EveEffect.hi_power)
    eve_active_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active)
    eve_module1_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_slot_effect_id])
    eve_module2_id = client.mk_eve_module()
    eve_module3_id = client.mk_eve_module(
        grp_id=eve_grp_id,
        attrs={eve_limit_attr_id: 2},
        eff_ids=[eve_active_effect_id],
        defeff_id=eve_active_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification - a module is never tried in a state higher than max state of its type: the
    # first module can be offline at most, the second online, the third active
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module1_id, eve_module2_id, eve_module3_id],
        val_options=ValOptions(module_state=True, max_group_active=True),
        max_count=5,
        state_add_module_max=consts.ApiModuleState.overload)
    assert api_counts == {eve_module1_id: 5, eve_module2_id: 5, eve_module3_id: 2}


def test_add_drone(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.drone_bandwidth_used)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.drone_bandwidth)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_drone1_id = client.mk_eve_drone(attrs={eve_use_attr_id: 5})
    eve_drone2_id = client.mk_eve_drone(attrs={eve_use_attr_id: 25})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 75})
    eve_char_id = client.mk_eve_item(attrs={eve_count_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.set_character(type_id=eve_char_id)
    # Verification - by default drones are tried in bay, where they are not limited
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone1_id, eve_drone2_id],
        val_options=ValOptions(launched_drone_count=True, drone_bandwidth_current=True),
        max_count=10)
    assert api_counts == {eve_drone1_id: 10, eve_drone2_id: 10}
    # Verification - launched drones are limited by count of active drones and by bandwidth
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone1_id, eve_drone2_id],
        val_options=ValOptions(launched_drone_count=True, drone_bandwidth_current=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space)
    assert api_counts == {eve_drone1_id: 5, eve_drone2_id: 3}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone1_id, eve_drone2_id],
        val_options=ValOptions(launched_drone_count=True, drone_bandwidth_current=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.engaging)
    assert api_counts == {eve_drone1_id: 5, eve_drone2_id: 3}
    # Verification - state of tried fighters is a separate setting
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone1_id, eve_drone2_id],
        val_options=ValOptions(launched_drone_count=True, drone_bandwidth_current=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space)
    assert api_counts == {eve_drone1_id: 10, eve_drone2_id: 10}


def test_add_fighter(client, consts):
    eve_heavy_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_is_heavy)
    eve_light_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_is_light)
    eve_support_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_is_support)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_max_heavy_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_heavy_slots)
    eve_max_light_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_light_slots)
    eve_max_support_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_support_slots)
    eve_fighter1_id = client.mk_eve_fighter(attrs={eve_heavy_attr_id: 1})
    eve_fighter2_id = client.mk_eve_fighter(attrs={eve_light_attr_id: 1})
    eve_fighter3_id = client.mk_eve_fighter(attrs={eve_support_attr_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={
        eve_max_attr_id: 5,
        eve_max_heavy_attr_id: 6,
        eve_max_light_attr_id: 3,
        eve_max_support_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification - by default fighters are tried in bay, where they are not limited
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id, eve_fighter3_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_heavy_fighter_count=True,
            launched_light_fighter_count=True,
            launched_support_fighter_count=True),
        max_count=10)
    assert api_counts == {eve_fighter1_id: 10, eve_fighter2_id: 10, eve_fighter3_id: 10}
    # Verification - launched heavy fighters are limited by tubes, light ones by slots of their
    # kind, and the ship has no slots for support ones
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id, eve_fighter3_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_heavy_fighter_count=True,
            launched_light_fighter_count=True,
            launched_support_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space)
    assert api_counts == {eve_fighter1_id: 5, eve_fighter2_id: 3}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id, eve_fighter3_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_heavy_fighter_count=True,
            launched_light_fighter_count=True,
            launched_support_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.engaging)
    assert api_counts == {eve_fighter1_id: 5, eve_fighter2_id: 3}
    # Verification - state of tried drones is a separate setting
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id, eve_fighter3_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_heavy_fighter_count=True,
            launched_light_fighter_count=True,
            launched_support_fighter_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space)
    assert api_counts == {eve_fighter1_id: 10, eve_fighter2_id: 10, eve_fighter3_id: 10}


def test_change_drone(client, consts):
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_drone_id = client.mk_eve_drone()
    eve_char_id = client.mk_eve_item(attrs={eve_max_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_character(type_id=eve_char_id)
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    api_drone3 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    api_drone4 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_drone5 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    # Verification - drones of the fit are launched, so there is no room for tried ones
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id],
        val_options=ValOptions(launched_drone_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space)
    assert api_counts == {}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id],
        val_options=ValOptions(launched_drone_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {}
    # Verification - drones of the fit are in bay while items are tried
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id],
        val_options=ValOptions(launched_drone_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space,
        state_change_drone=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_drone_id: 5}
    assert api_drone1.update().state == consts.ApiMinionState.in_space
    assert api_drone2.update().state == consts.ApiMinionState.in_space
    assert api_drone3.update().state == consts.ApiMinionState.in_space
    assert api_drone4.update().state == consts.ApiMinionState.engaging
    assert api_drone5.update().state == consts.ApiMinionState.engaging


def test_change_fighter(client, consts):
    eve_heavy_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_is_heavy)
    eve_light_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_is_light)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_max_heavy_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_heavy_slots)
    eve_max_light_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_light_slots)
    eve_fighter1_id = client.mk_eve_fighter(attrs={eve_heavy_attr_id: 1})
    eve_fighter2_id = client.mk_eve_fighter(attrs={eve_light_attr_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 5, eve_max_heavy_attr_id: 4, eve_max_light_attr_id: 3})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id, state=consts.ApiMinionState.in_space)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter1_id, state=consts.ApiMinionState.in_space)
    api_fighter3 = api_fit.add_fighter(type_id=eve_fighter1_id, state=consts.ApiMinionState.in_space)
    api_fighter4 = api_fit.add_fighter(type_id=eve_fighter1_id, state=consts.ApiMinionState.engaging)
    # Verification - fighters of the fit are launched, so only one tube is left
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_light_fighter_count=True,
            launched_heavy_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space)
    assert api_counts == {eve_fighter2_id: 1}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_light_fighter_count=True,
            launched_heavy_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_drone=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_fighter2_id: 1}
    # Verification - fighters of the fit are in bay while items are tried
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter1_id, eve_fighter2_id],
        val_options=ValOptions(
            launched_fighter_count=True,
            launched_light_fighter_count=True,
            launched_heavy_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_fighter1_id: 4, eve_fighter2_id: 3}
    assert api_fighter1.update().state == consts.ApiMinionState.in_space
    assert api_fighter2.update().state == consts.ApiMinionState.in_space
    assert api_fighter3.update().state == consts.ApiMinionState.in_space
    assert api_fighter4.update().state == consts.ApiMinionState.engaging


def test_change_to_launched(client, consts):
    eve_max_drone_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_max_fighter_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_drone_id = client.mk_eve_drone()
    eve_fighter_id = client.mk_eve_fighter()
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_fighter_attr_id: 3})
    eve_char_id = client.mk_eve_item(attrs={eve_max_drone_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.set_character(type_id=eve_char_id)
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    api_drone3 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    # Verification - drones and fighters of the fit can be switched to any state, here they are
    # launched while items are tried
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id, eve_fighter_id],
        val_options=ValOptions(launched_drone_count=True, launched_fighter_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_drone=consts.ApiMinionState.in_space,
        state_change_fighter=consts.ApiMinionState.engaging)
    assert api_counts == {eve_drone_id: 2, eve_fighter_id: 1}
    assert api_drone1.update().state == consts.ApiMinionState.in_bay
    assert api_drone2.update().state == consts.ApiMinionState.in_bay
    assert api_drone3.update().state == consts.ApiMinionState.in_bay
    assert api_fighter1.update().state == consts.ApiMinionState.in_bay
    assert api_fighter2.update().state == consts.ApiMinionState.in_bay


def test_change_bay(client, consts):
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_drone_bay_attr_id = client.mk_eve_attr(id_=consts.EveAttr.drone_capacity)
    eve_fighter_bay_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_max_drone_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_max_fighter_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_drone_id = client.mk_eve_drone(attrs={eve_volume_attr_id: 10})
    eve_fighter_id = client.mk_eve_fighter(attrs={eve_volume_attr_id: 100, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={
        eve_drone_bay_attr_id: 80,
        eve_fighter_bay_attr_id: 4500,
        eve_max_fighter_attr_id: 5})
    eve_char_id = client.mk_eve_item(attrs={eve_max_drone_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.set_character(type_id=eve_char_id)
    for _ in range(5):
        api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    for _ in range(3):
        api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    # Verification - drones and fighters of the fit are not removed while items are tried, so they
    # still take space in their bays: 3 more drones and 2 more squads fit there, while 5 of each
    # could be launched
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id, eve_fighter_id],
        val_options=ValOptions(
            drone_bay=True,
            launched_drone_count=True,
            fighter_bay_all=True,
            launched_fighter_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_drone=consts.ApiMinionState.in_bay,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_drone_id: 3, eve_fighter_id: 2}
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id, eve_fighter_id],
        val_options=ValOptions(launched_drone_count=True, launched_fighter_count=True),
        max_count=10,
        state_add_drone=consts.ApiMinionState.in_space,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_drone=consts.ApiMinionState.in_bay,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_drone_id: 5, eve_fighter_id: 5}


def test_change_ignore_current_fails(client, consts):
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_bay_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_tubes)
    eve_fighter_id = client.mk_eve_fighter(attrs={eve_volume_attr_id: 100, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_bay_attr_id: 2700, eve_max_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    # Verification - the fit is valid as it is, with room for one more squad in bay
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter_id],
        val_options=ValOptions(fighter_bay_inbay=True, launched_fighter_count=True),
        max_count=10)
    assert api_counts == {eve_fighter_id: 1}
    # Verification - with all the fighters of the fit in bay, the fit does not pass the bay check
    # anymore
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter_id],
        val_options=ValOptions(fighter_bay_inbay=True, launched_fighter_count=True),
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {}
    # Verification - current fails are collected after states are changed, so fighters which fail
    # the bay check only in the changed state are ignored too. Tried fighters are launched and
    # take no space in bay
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_fighter_id],
        val_options=ValOptions(fighter_bay_inbay=True, launched_fighter_count=True),
        ignore_current_fails=True,
        max_count=10,
        state_add_fighter=consts.ApiMinionState.in_space,
        state_change_fighter=consts.ApiMinionState.in_bay)
    assert api_counts == {eve_fighter_id: 5}


def test_change_restored(client, consts):
    eve_autocharge_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_abil_launch_bomb_type)
    eve_autocharge_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_autocharge,
        cat_id=consts.EveEffCat.active)
    eve_charge_id = client.mk_eve_item()
    eve_drone_id = client.mk_eve_drone()
    eve_fighter_id = client.mk_eve_fighter(
        attrs={eve_autocharge_attr_id: eve_charge_id},
        eff_ids=[eve_autocharge_effect_id],
        defeff_id=eve_autocharge_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    api_drone3 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    api_fighter3 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_autocharge1 = api_fighter1.autocharges[eve_autocharge_effect_id]
    api_autocharge2 = api_fighter2.autocharges[eve_autocharge_effect_id]
    api_autocharge3 = api_fighter3.autocharges[eve_autocharge_effect_id]
    api_autocharge2.change_autocharge(state=False)
    # Action
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone_id, eve_fighter_id],
        val_options=ValOptions(),
        max_count=3,
        state_change_drone=consts.ApiMinionState.in_bay,
        state_change_fighter=consts.ApiMinionState.engaging)
    # Verification - drones and fighters have the states they had, both the ones which were
    # switched and the ones which already were in the requested state; no tried item is left, and
    # autocharges are as they were
    assert api_counts == {eve_drone_id: 3, eve_fighter_id: 3}
    api_fit.update()
    assert api_fit.drones.keys() == {api_drone1.id, api_drone2.id, api_drone3.id}
    assert api_fit.fighters.keys() == {api_fighter1.id, api_fighter2.id, api_fighter3.id}
    assert api_drone1.update().state == consts.ApiMinionState.in_bay
    assert api_drone2.update().state == consts.ApiMinionState.in_space
    assert api_drone3.update().state == consts.ApiMinionState.engaging
    assert api_fighter1.update().state == consts.ApiMinionState.in_bay
    assert api_fighter2.update().state == consts.ApiMinionState.in_space
    assert api_fighter3.update().state == consts.ApiMinionState.engaging
    assert api_autocharge1.update().state is True
    assert api_autocharge2.update().state is False
    assert api_autocharge3.update().state is True


def test_change_restored_batch(client, consts):
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_active_drones)
    eve_drone_id = client.mk_eve_drone()
    eve_fighter_id = client.mk_eve_fighter()
    eve_char_id = client.mk_eve_item(attrs={eve_max_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_character(type_id=eve_char_id)
    api_drone1 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_space)
    api_drone2 = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_space)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_other_fleet = api_sol.create_fleet()
    api_other_fleet.remove()
    # Action
    with api_fit.batch() as api_fit_batch:
        api_counts = api_fit_batch.try_fit_items(
            type_ids=[eve_drone_id],
            val_options=ValOptions(launched_drone_count=True),
            max_count=10,
            state_add_drone=consts.ApiMinionState.in_space,
            state_change_drone=consts.ApiMinionState.in_bay,
            state_change_fighter=consts.ApiMinionState.in_bay)
    # Verification - states are put back when the try is a part of a batch
    assert api_counts == {eve_drone_id: 5}
    assert api_drone1.update().state == consts.ApiMinionState.in_space
    assert api_drone2.update().state == consts.ApiMinionState.engaging
    assert api_fighter1.update().state == consts.ApiMinionState.in_space
    assert api_fighter2.update().state == consts.ApiMinionState.engaging
    # Action & verification - and when the batch fails after the try
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'FLT-001',
            'message': f'failed to remove fleet: fleet {api_other_fleet.id} not found',
    }) as api_sol_batch:
        api_sol_batch.try_fit_items(
            fit_id=api_fit.id,
            type_ids=[eve_drone_id],
            val_options=ValOptions(launched_drone_count=True),
            max_count=10,
            state_add_drone=consts.ApiMinionState.in_space,
            state_change_drone=consts.ApiMinionState.in_bay,
            state_change_fighter=consts.ApiMinionState.in_bay)
        api_sol_batch.remove_fleet(fleet_id=api_other_fleet.id)
    assert api_drone1.update().state == consts.ApiMinionState.in_space
    assert api_drone2.update().state == consts.ApiMinionState.engaging
    assert api_fighter1.update().state == consts.ApiMinionState.in_space
    assert api_fighter2.update().state == consts.ApiMinionState.engaging
