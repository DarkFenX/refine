from fw import check_no_field
from fw.api import ValOptions


def test_item_booster(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_booster(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_booster(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_booster_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_booster = api_fit.add_booster(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_booster.change_booster(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_booster.id]
    # Action
    api_booster.change_booster(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_character(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_character(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_char = api_fit.set_character(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_char.id]


def test_item_character_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_char = api_fit.set_character(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_char.change_character(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_char.id]
    # Action
    api_char.change_character(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_charge(client):
    eve_module_id = client.mk_eve_item()
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.charge.id]


def test_item_charge_switch_type_id(client):
    eve_module_id = client.mk_eve_item()
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.charge.change_charge(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_module.charge.id]
    # Action
    api_module.charge.change_charge(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_drone(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_drone(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_drone(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_drone_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_drone.change_drone(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_drone.id]
    # Action
    api_drone.change_drone(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_fighter(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_fighter(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_fighter(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_fighter_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter.change_fighter(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_fighter.id]
    # Action
    api_fighter.change_fighter(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_fw_effect(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_fw_effect(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_fw_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_fw_effect_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fw_effect = api_fit.add_fw_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fw_effect.change_fw_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_fw_effect.id]
    # Action
    api_fw_effect.change_fw_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_implant(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_implant(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_implant_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_implant.change_implant(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_implant.id]
    # Action
    api_implant.change_implant(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_module_high(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.high)
    api_not_loaded = api_fit.add_module(type_id=eve_not_loaded_id, rack=consts.Rack.high)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_module_high_switch_type_id(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.high)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_module.id]
    # Action
    api_module.change_module(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_module_low(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.low)
    api_not_loaded = api_fit.add_module(type_id=eve_not_loaded_id, rack=consts.Rack.low)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_module_low_switch_type_id(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.low)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_module.id]
    # Action
    api_module.change_module(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_module_mid(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.mid)
    api_not_loaded = api_fit.add_module(type_id=eve_not_loaded_id, rack=consts.Rack.mid)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_module_mid_switch_type_id(client, consts):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_loaded_id, rack=consts.Rack.mid)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_module.id]
    # Action
    api_module.change_module(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_proj_effect(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_proj_effect(type_id=eve_loaded_id)
    api_not_loaded = api_sol.add_proj_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_proj_effect_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_proj_effect = api_sol.add_proj_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_proj_effect.change_proj_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_proj_effect.id]
    # Action
    api_proj_effect.change_proj_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_rig(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_rig(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_rig(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_rig_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig = api_fit.add_rig(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_rig.change_rig(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_rig.id]
    # Action
    api_rig.change_rig(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_service(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_service(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_service(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_service_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service = api_fit.add_service(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_service.change_service(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_service.id]
    # Action
    api_service.change_service(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_ship(client):
    eve_loaded_id = client.mk_eve_ship()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_ship = api_fit.set_ship(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_ship.id]


def test_item_ship_switch_type_id(client):
    eve_loaded_id = client.mk_eve_ship()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_ship.change_ship(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_ship.id]
    # Action
    api_ship.change_ship(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_skill(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_loaded_id, level=1)
    api_not_loaded = api_fit.add_skill(type_id=eve_not_loaded_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_skill_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_loaded_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_skill.change_skill(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_skill.id]
    # Action
    api_skill.change_skill(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_stance(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_stance(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_stance = api_fit.set_stance(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_stance.id]


def test_item_stance_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_stance = api_fit.set_stance(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_stance.change_stance(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_stance.id]
    # Action
    api_stance.change_stance(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_subsystem(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_subsystem(type_id=eve_loaded_id)
    api_not_loaded = api_fit.add_subsystem(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_subsystem_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_subsystem = api_fit.add_subsystem(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_subsystem.change_subsystem(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_subsystem.id]
    # Action
    api_subsystem.change_subsystem(type_id=eve_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_sw_effect(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_loaded_id)
    api_not_loaded = api_sol.add_sw_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_sw_effect_switch_type_id(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect = api_sol.add_sw_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_sw_effect.change_sw_effect(type_id=eve_not_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_sw_effect.id]
    # Action
    api_sw_effect.change_sw_effect(type_id=eve_loaded_id)
    # Verification
    api_val = api_sol.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_item_dynamic_bare(client):
    # Dynamic types are loaded only as mutated items, not on their own
    eve_base_item_id = client.mk_eve_item()
    eve_mutated_item_id = client.mk_eve_item(is_dynamic=True)
    eve_mutator_id = client.mk_eve_mutator(items=[([eve_base_item_id], eve_mutated_item_id)])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_base_item_id, mutation=eve_mutator_id)
    api_not_loaded = api_fit.add_module(type_id=eve_mutated_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_not_loaded.id]


def test_item_dynamic_switch_type_id(client):
    eve_base_item_id = client.mk_eve_item()
    eve_mutated_item_id = client.mk_eve_item(is_dynamic=True)
    eve_mutator_id = client.mk_eve_mutator(items=[([eve_base_item_id], eve_mutated_item_id)])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_base_item_id, mutation=eve_mutator_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_mutated_item_id)
    # Verification - mutator has no mutation for a dynamic base type, which is not loaded on its own
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_module.id]
    # Action
    api_module.change_module(type_id=eve_base_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_known_failures(client):
    eve_loaded_id = client.mk_eve_item()
    eve_not_loaded1_id = client.alloc_item_id()
    eve_not_loaded2_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_other_item = api_fit.add_implant(type_id=eve_loaded_id)
    api_other_skill = api_fit.add_skill(type_id=eve_loaded_id, level=1)
    api_module1 = api_fit.add_module(type_id=eve_not_loaded1_id)
    api_module2 = api_fit.add_module(type_id=eve_not_loaded1_id)
    api_skill1 = api_fit.add_skill(type_id=eve_not_loaded1_id, level=1)
    api_skill2 = api_fit.add_skill(type_id=eve_not_loaded2_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=[api_module1.id]))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == sorted([api_module2.id, api_skill1.id, api_skill2.id])
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=[api_skill1.id]))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == sorted([api_module1.id, api_module2.id, api_skill2.id])
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=[api_module1.id, api_module2.id]))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == sorted([api_skill1.id, api_skill2.id])
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=[api_skill2.id, api_skill1.id]))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == sorted([api_module1.id, api_module2.id])
    api_val = api_fit.validate(options=ValOptions(
        not_loaded_item=[api_module1.id, api_skill1.id, api_module2.id, api_skill2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=[
        api_module1.id, api_other_item.id, api_skill1.id, api_module2.id, api_other_skill.id, api_skill2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_state(client, consts):
    eve_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_not_loaded_id, state=False)
    api_ship = api_fit.set_ship(type_id=eve_not_loaded_id, state=False)
    api_module = api_fit.add_module(
        type_id=eve_not_loaded_id,
        state=consts.ApiModuleState.disabled,
        charge_type_id=eve_not_loaded_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == sorted([api_implant.id, api_ship.id, api_module.id, api_module.charge.id])


def test_src_switch(client):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_skill1_id = client.mk_eve_item(datas=[eve_d1, eve_d2])
    eve_skill2_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_item(datas=[eve_d1], id_=eve_skill2_id)
    eve_skill3_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_item(datas=[eve_d2], id_=eve_skill3_id)
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill1_id, level=1)
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=1)
    api_skill3 = api_fit.add_skill(type_id=eve_skill3_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_skill3.id]
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_skill2.id]
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(not_loaded_item=True))
    assert api_val.passed is False
    assert api_val.details.not_loaded_item == [api_skill3.id]
