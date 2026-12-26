from fw import check_no_field
from fw.api import ValOptions


def test_slots(client, consts):
    eve_high_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hi_slots)
    eve_mid_attr_id = client.mk_eve_attr(id_=consts.EveAttr.med_slots)
    eve_low_attr_id = client.mk_eve_attr(id_=consts.EveAttr.low_slots)
    eve_high_module_id = client.mk_eve_module(rack=consts.Rack.high)
    eve_mid_module_id = client.mk_eve_module(rack=consts.Rack.mid)
    eve_low_module_id = client.mk_eve_module(rack=consts.Rack.low)
    eve_ship_id = client.mk_eve_ship(attrs={eve_high_attr_id: 3, eve_mid_attr_id: 2, eve_low_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_high_module_id, rack=consts.Rack.high)
    api_fit.add_module(type_id=eve_low_module_id, rack=consts.Rack.low)
    # Verification - a type is reported with count of free slots, a type with no free slot is not
    # reported at all
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_high_module_id, eve_mid_module_id, eve_low_module_id],
        val_options=ValOptions(high_slot_count=True, mid_slot_count=True, low_slot_count=True),
        max_count=5)
    assert api_counts == {eve_high_module_id: 2, eve_mid_module_id: 2}


def test_resource(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    eve_module1_id = client.mk_eve_module(attrs={eve_use_attr_id: 50})
    eve_module2_id = client.mk_eve_module(attrs={eve_use_attr_id: 30})
    eve_module3_id = client.mk_eve_module(attrs={eve_use_attr_id: 100})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    # Verification - 75 CPU is left
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module1_id, eve_module2_id, eve_module3_id],
        val_options=ValOptions(cpu_optimistic=True),
        max_count=5)
    assert api_counts == {eve_module1_id: 1, eve_module2_id: 2}


def test_lowest_limit(client, consts):
    # Several validations limit count of the same type, the strictest one defines it
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    eve_slot_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hi_slots)
    eve_limit_attr_id = client.mk_eve_attr(id_=consts.EveAttr.max_group_fitted)
    eve_grp1_id = client.mk_eve_item_group()
    eve_grp2_id = client.mk_eve_item_group()
    eve_grp3_id = client.mk_eve_item_group()
    eve_module1_id = client.mk_eve_module(grp_id=eve_grp1_id, attrs={eve_use_attr_id: 10, eve_limit_attr_id: 3})
    eve_module2_id = client.mk_eve_module(grp_id=eve_grp2_id, attrs={eve_use_attr_id: 30, eve_limit_attr_id: 6})
    eve_module3_id = client.mk_eve_module(grp_id=eve_grp3_id, attrs={eve_use_attr_id: 10, eve_limit_attr_id: 6})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 100, eve_slot_attr_id: 4})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification - the first module is limited by its group, the second by CPU, the third by slots
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_module1_id, eve_module2_id, eve_module3_id],
        val_options=ValOptions(cpu_optimistic=True, high_slot_count=True, max_group_fitted=True),
        max_count=5)
    assert api_counts == {eve_module1_id: 3, eve_module2_id: 3, eve_module3_id: 4}


def test_drone_bay(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.drone_capacity)
    eve_drone1_id = client.mk_eve_drone(attrs={eve_use_attr_id: 25})
    eve_drone2_id = client.mk_eve_drone(attrs={eve_use_attr_id: 10})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_drone(type_id=eve_drone1_id)
    # Verification - 100 m3 is left
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_drone1_id, eve_drone2_id],
        val_options=ValOptions(drone_bay=True),
        max_count=20)
    assert api_counts == {eve_drone1_id: 4, eve_drone2_id: 10}


def test_single_item_kinds(client):
    eve_booster_id = client.mk_eve_booster()
    eve_implant_id = client.mk_eve_implant()
    eve_subsystem_id = client.mk_eve_subsystem()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification - boosters, implants and subsystems are not counted, even when they have no slot
    # and slot index validations are disabled
    api_counts = api_fit.try_fit_items(
        type_ids=[eve_booster_id, eve_implant_id, eve_subsystem_id],
        val_options=ValOptions(),
        max_count=5)
    assert api_counts == {eve_booster_id: 1, eve_implant_id: 1, eve_subsystem_id: 1}


def test_no_limit(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_booster_id = client.mk_eve_booster()
    eve_charge_id = client.mk_eve_charge(grp_id=eve_grp_id)
    eve_drone_id = client.mk_eve_drone()
    eve_fighter_id = client.mk_eve_fighter()
    eve_implant_id = client.mk_eve_implant()
    eve_module_id = client.mk_eve_module()
    eve_rig_id = client.mk_eve_rig()
    eve_service_id = client.mk_eve_service()
    eve_stance_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, grp_id=consts.EveItemGrp.ship_modifier)
    eve_subsystem_id = client.mk_eve_subsystem()
    eve_launcher_id = client.mk_eve_module(attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_launcher1 = api_fit.add_module(type_id=eve_launcher_id)
    api_launcher2 = api_fit.add_module(type_id=eve_launcher_id)
    # Verification - when nothing limits a type, it is reported with the max count. A stance
    # replaces the previous one, and boosters, implants, subsystems and charges are not counted,
    # the latter even with several modules for them
    api_counts = api_fit.try_fit_items(
        type_ids=[
            eve_booster_id,
            eve_charge_id,
            eve_drone_id,
            eve_fighter_id,
            eve_implant_id,
            eve_module_id,
            eve_rig_id,
            eve_service_id,
            eve_stance_id,
            eve_subsystem_id],
        val_options=ValOptions(),
        max_count=3)
    assert api_counts == {
        eve_booster_id: 1,
        eve_charge_id: 1,
        eve_drone_id: 3,
        eve_fighter_id: 3,
        eve_implant_id: 1,
        eve_module_id: 3,
        eve_rig_id: 3,
        eve_service_id: 3,
        eve_stance_id: 1,
        eve_subsystem_id: 1}
    # Tried items are removed from fit after trying them
    api_fit.update()
    assert api_fit.modules.high.map(lambda m: m.id) == [api_launcher1.id, api_launcher2.id]
    with check_no_field():
        api_launcher1.update().charge  # ruff:ignore[useless-expression]
    with check_no_field():
        api_launcher2.update().charge  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.boosters  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.drones  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.fighters  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.implants  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.rigs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.services  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.stance  # ruff:ignore[useless-expression]
    with check_no_field():
        api_fit.subsystems  # ruff:ignore[useless-expression]


def test_out_of_range(client):
    eve_drone_id = client.mk_eve_drone()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification - max count is clamped into the range it is allowed to have
    api_counts = api_fit.try_fit_items(type_ids=[eve_drone_id], val_options=ValOptions(), max_count=-3)
    assert api_counts == {eve_drone_id: 1}
    api_counts = api_fit.try_fit_items(type_ids=[eve_drone_id], val_options=ValOptions(), max_count=0)
    assert api_counts == {eve_drone_id: 1}
    api_counts = api_fit.try_fit_items(type_ids=[eve_drone_id], val_options=ValOptions(), max_count=5000)
    assert api_counts == {eve_drone_id: 5000}
    api_counts = api_fit.try_fit_items(type_ids=[eve_drone_id], val_options=ValOptions(), max_count=5001)
    assert api_counts == {eve_drone_id: 5000}
