from fw import check_no_field
from fw.api import ValOptions


def test_kind_autocharge(client, consts):
    # Autocharges are not subjects for validation
    eve_autocharge_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_abil_launch_bomb_type)
    eve_effect_id = client.mk_eve_effect(id_=consts.EveEffect.ftr_abil_launch_bomb, cat_id=consts.EveEffCat.active)
    eve_charge_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    eve_fighter_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.fighter,
        attrs={eve_autocharge_attr_id: eve_charge_id},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    assert len(api_fighter.autocharges) == 1
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_kind_booster(client, consts):
    eve_slot_attr_id = client.mk_eve_attr(id_=consts.EveAttr.boosterness)
    eve_booster_id = client.mk_eve_item(cat_id=consts.EveItemCat.implant, attrs={eve_slot_attr_id: 1})
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_booster(type_id=eve_booster_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_booster(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_booster_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.booster),
        api_other2.id: (consts.ApiDetectedItemKind.booster, consts.ApiDetectedItemKind.implant)}


def test_kind_character(client, consts):
    eve_character_id = client.mk_eve_item(grp_id=consts.EveItemGrp.character)
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_character(type_id=eve_character_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.set_character(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_character_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.character),
        api_other2.id: (consts.ApiDetectedItemKind.character, consts.ApiDetectedItemKind.implant)}


def test_kind_charge(client, consts):
    eve_charge_id = client.mk_eve_item(cat_id=consts.EveItemCat.charge)
    eve_rack_effect_id = client.mk_eve_effect(id_=consts.EveEffect.hi_power)
    eve_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rack_effect_id])
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, rack=consts.Rack.high, charge_type_id=eve_charge_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module = api_fit.add_module(type_id=eve_module_id, rack=consts.Rack.high, charge_type_id=eve_other_id)
    api_other = api_fit.add_implant(type_id=eve_charge_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_module.charge.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.charge),
        api_other.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.implant)}


def test_kind_drone(client, consts):
    eve_drone_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.charge)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_drone(type_id=eve_drone_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_drone(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_drone_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.drone),
        api_other2.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.implant)}


def test_kind_fighter(client, consts):
    eve_fighter_id = client.mk_eve_item(cat_id=consts.EveItemCat.fighter)
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.charge)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_fighter(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_fighter_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.fighter),
        api_other2.id: (consts.ApiDetectedItemKind.fighter, consts.ApiDetectedItemKind.implant)}


def test_kind_implant(client, consts):
    eve_slot_attr_id = client.mk_eve_attr(id_=consts.EveAttr.implantness)
    eve_implant_id = client.mk_eve_item(cat_id=consts.EveItemCat.implant, attrs={eve_slot_attr_id: 1})
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_implant_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_implant(type_id=eve_other_id)
    api_other2 = api_fit.add_booster(type_id=eve_implant_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.implant),
        api_other2.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster)}


def test_kind_module_high(client, consts):
    eve_rack_effect_id = client.mk_eve_effect(id_=consts.EveEffect.hi_power)
    eve_ship_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rack_effect_id])
    eve_struct_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.structure_module, eff_ids=[eve_rack_effect_id])
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.high)
    api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.high)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_module(type_id=eve_other_id, rack=consts.Rack.high)
    api_other2 = api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.low)
    api_other3 = api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.low)
    api_other4 = api_fit.add_implant(type_id=eve_ship_module_id)
    api_other5 = api_fit.add_implant(type_id=eve_struct_module_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.module_high),
        api_other2.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.module_low),
        api_other3.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.module_low),
        api_other4.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.implant),
        api_other5.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.implant)}


def test_kind_module_mid(client, consts):
    eve_rack_effect_id = client.mk_eve_effect(id_=consts.EveEffect.med_power)
    eve_ship_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rack_effect_id])
    eve_struct_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.structure_module, eff_ids=[eve_rack_effect_id])
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.mid)
    api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.mid)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_module(type_id=eve_other_id, rack=consts.Rack.mid)
    api_other2 = api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.high)
    api_other3 = api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.high)
    api_other4 = api_fit.add_implant(type_id=eve_ship_module_id)
    api_other5 = api_fit.add_implant(type_id=eve_struct_module_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.module_mid),
        api_other2.id: (consts.ApiDetectedItemKind.module_mid, consts.ApiDetectedItemKind.module_high),
        api_other3.id: (consts.ApiDetectedItemKind.module_mid, consts.ApiDetectedItemKind.module_high),
        api_other4.id: (consts.ApiDetectedItemKind.module_mid, consts.ApiDetectedItemKind.implant),
        api_other5.id: (consts.ApiDetectedItemKind.module_mid, consts.ApiDetectedItemKind.implant)}


def test_kind_module_low(client, consts):
    eve_rack_effect_id = client.mk_eve_effect(id_=consts.EveEffect.lo_power)
    eve_ship_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rack_effect_id])
    eve_struct_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.structure_module, eff_ids=[eve_rack_effect_id])
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.low)
    api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.low)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_module(type_id=eve_other_id, rack=consts.Rack.low)
    api_other2 = api_fit.add_module(type_id=eve_ship_module_id, rack=consts.Rack.mid)
    api_other3 = api_fit.add_module(type_id=eve_struct_module_id, rack=consts.Rack.mid)
    api_other4 = api_fit.add_implant(type_id=eve_ship_module_id)
    api_other5 = api_fit.add_implant(type_id=eve_struct_module_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.module_low),
        api_other2.id: (consts.ApiDetectedItemKind.module_low, consts.ApiDetectedItemKind.module_mid),
        api_other3.id: (consts.ApiDetectedItemKind.module_low, consts.ApiDetectedItemKind.module_mid),
        api_other4.id: (consts.ApiDetectedItemKind.module_low, consts.ApiDetectedItemKind.implant),
        api_other5.id: (consts.ApiDetectedItemKind.module_low, consts.ApiDetectedItemKind.implant)}


def test_kind_rig(client, consts):
    eve_rig_effect_id = client.mk_eve_effect(id_=consts.EveEffect.rig_slot)
    eve_ship_rig_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rig_effect_id])
    eve_struct_rig_id = client.mk_eve_item(cat_id=consts.EveItemCat.structure_module, eff_ids=[eve_rig_effect_id])
    eve_other_id = client.mk_eve_item(grp_id=consts.EveItemGrp.character)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_rig(type_id=eve_ship_rig_id)
    api_fit.add_rig(type_id=eve_struct_rig_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_rig(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_ship_rig_id)
    api_other3 = api_fit.add_implant(type_id=eve_struct_rig_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.character, consts.ApiDetectedItemKind.rig),
        api_other2.id: (consts.ApiDetectedItemKind.rig, consts.ApiDetectedItemKind.implant),
        api_other3.id: (consts.ApiDetectedItemKind.rig, consts.ApiDetectedItemKind.implant)}


def test_kind_service(client, consts):
    eve_rig_effect_id = client.mk_eve_effect(id_=consts.EveEffect.service_slot)
    eve_ship_service_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_rig_effect_id])
    eve_struct_service_id = client.mk_eve_item(cat_id=consts.EveItemCat.structure_module, eff_ids=[eve_rig_effect_id])
    eve_other_id = client.mk_eve_item(grp_id=consts.EveItemGrp.character)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_service(type_id=eve_ship_service_id)
    api_fit.add_service(type_id=eve_struct_service_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_service(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_ship_service_id)
    api_other3 = api_fit.add_implant(type_id=eve_struct_service_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.character, consts.ApiDetectedItemKind.service),
        api_other2.id: (consts.ApiDetectedItemKind.service, consts.ApiDetectedItemKind.implant),
        api_other3.id: (consts.ApiDetectedItemKind.service, consts.ApiDetectedItemKind.implant)}


def test_kind_ship(client, consts):
    eve_ship_id = client.mk_eve_item(cat_id=consts.EveItemCat.ship)
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.set_ship(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_ship_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.ship),
        api_other2.id: (consts.ApiDetectedItemKind.ship, consts.ApiDetectedItemKind.implant)}


def test_kind_skill(client, consts):
    eve_skill_id = client.mk_eve_skill()
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.charge)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_skill(type_id=eve_skill_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_skill(type_id=eve_other_id, level=1)
    api_other2 = api_fit.add_implant(type_id=eve_skill_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.skill),
        api_other2.id: (consts.ApiDetectedItemKind.skill, consts.ApiDetectedItemKind.implant)}


def test_kind_stance(client, consts):
    eve_stance_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, grp_id=consts.EveItemGrp.ship_modifier)
    eve_other_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_stance(type_id=eve_stance_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.set_stance(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_stance_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.stance),
        api_other2.id: (consts.ApiDetectedItemKind.stance, consts.ApiDetectedItemKind.implant)}


def test_kind_subsystem(client, consts):
    eve_subsystem_id = client.mk_eve_item(cat_id=consts.EveItemCat.subsystem)
    eve_other_id = client.mk_eve_item(grp_id=consts.EveItemGrp.character)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_subsystem(type_id=eve_subsystem_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_other1 = api_fit.add_subsystem(type_id=eve_other_id)
    api_other2 = api_fit.add_implant(type_id=eve_subsystem_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_other1.id: (consts.ApiDetectedItemKind.character, consts.ApiDetectedItemKind.subsystem),
        api_other2.id: (consts.ApiDetectedItemKind.subsystem, consts.ApiDetectedItemKind.implant)}


def test_no_matches(client, consts):
    eve_item_id = client.mk_eve_item(cat_id=consts.EveItemCat.module)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_rig(type_id=eve_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {api_item.id: (None, consts.ApiDetectedItemKind.rig)}


def test_multiple_matches_implant(client, consts):
    eve_booster_attr_id = client.mk_eve_attr(id_=consts.EveAttr.boosterness)
    eve_implant_attr_id = client.mk_eve_attr(id_=consts.EveAttr.implantness)
    eve_item_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
        attrs={eve_booster_attr_id: 1, eve_implant_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_booster = api_fit.add_booster(type_id=eve_item_id)
    api_implant = api_fit.add_implant(type_id=eve_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_booster.id: (None, consts.ApiDetectedItemKind.booster),
        api_implant.id: (None, consts.ApiDetectedItemKind.implant)}


def test_multiple_matches_module(client, consts):
    eve_high_effect_id = client.mk_eve_effect(id_=consts.EveEffect.hi_power)
    eve_mid_effect_id = client.mk_eve_effect(id_=consts.EveEffect.med_power)
    eve_rig_effect_id = client.mk_eve_effect(id_=consts.EveEffect.rig_slot)
    eve_ship_module1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        eff_ids=[eve_high_effect_id, eve_mid_effect_id])
    eve_ship_module2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        eff_ids=[eve_high_effect_id, eve_rig_effect_id])
    eve_struct_module1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.structure_module,
        eff_ids=[eve_high_effect_id, eve_mid_effect_id])
    eve_struct_module2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.structure_module,
        eff_ids=[eve_high_effect_id, eve_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship_module1 = api_fit.add_module(type_id=eve_ship_module1_id, rack=consts.Rack.high)
    api_ship_module2 = api_fit.add_module(type_id=eve_ship_module2_id, rack=consts.Rack.high)
    api_struct_module1 = api_fit.add_module(type_id=eve_struct_module1_id, rack=consts.Rack.high)
    api_struct_module2 = api_fit.add_module(type_id=eve_struct_module2_id, rack=consts.Rack.high)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_ship_module1.id: (None, consts.ApiDetectedItemKind.module_high),
        api_ship_module2.id: (None, consts.ApiDetectedItemKind.module_high),
        api_struct_module1.id: (None, consts.ApiDetectedItemKind.module_high),
        api_struct_module2.id: (None, consts.ApiDetectedItemKind.module_high)}


def test_known_failures(client, consts):
    eve_slot_attr_id = client.mk_eve_attr(id_=consts.EveAttr.implantness)
    eve_implant_id = client.mk_eve_item(cat_id=consts.EveItemCat.implant, attrs={eve_slot_attr_id: 1})
    eve_charge_id = client.mk_eve_item(cat_id=consts.EveItemCat.charge)
    eve_drone_id = client.mk_eve_item(cat_id=consts.EveItemCat.drone)
    eve_skill_id = client.mk_eve_skill()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_other_item = api_fit.add_drone(type_id=eve_drone_id)
    api_other_skill = api_fit.add_skill(type_id=eve_skill_id, level=1)
    api_fit.add_implant(type_id=eve_implant_id)
    api_booster1 = api_fit.add_booster(type_id=eve_implant_id)
    api_booster2 = api_fit.add_booster(type_id=eve_implant_id)
    api_skill1 = api_fit.add_skill(type_id=eve_charge_id, level=1)
    api_skill2 = api_fit.add_skill(type_id=eve_drone_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=[api_booster1.id]))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_booster2.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster),
        api_skill1.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.skill),
        api_skill2.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.skill)}
    api_val = api_fit.validate(options=ValOptions(item_kind=[api_skill1.id]))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_booster1.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster),
        api_booster2.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster),
        api_skill2.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.skill)}
    api_val = api_fit.validate(options=ValOptions(item_kind=[api_booster1.id, api_booster2.id]))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_skill1.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.skill),
        api_skill2.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.skill)}
    api_val = api_fit.validate(options=ValOptions(item_kind=[api_skill2.id, api_skill1.id]))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_booster1.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster),
        api_booster2.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.booster)}
    api_val = api_fit.validate(options=ValOptions(
        item_kind=[api_booster1.id, api_skill1.id, api_booster2.id, api_skill2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    api_val = api_fit.validate(options=ValOptions(item_kind=[
        api_booster1.id, api_other_item.id, api_skill1.id, api_booster2.id, api_other_skill.id, api_skill2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_mutation_effect(client, consts):
    eve_high_effect_id = client.mk_eve_effect(id_=consts.EveEffect.hi_power)
    eve_mid_effect_id = client.mk_eve_effect(id_=consts.EveEffect.med_power)
    eve_base_module_id = client.mk_eve_item(cat_id=consts.EveItemCat.module, eff_ids=[eve_high_effect_id])
    eve_mutated_module_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        is_dynamic=True,
        eff_ids=[eve_mid_effect_id])
    eve_mutator_id = client.mk_eve_mutator(items=[([eve_base_module_id], eve_mutated_module_id)])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_high_module = api_fit.add_module(type_id=eve_base_module_id, rack=consts.Rack.high)
    api_mid_module = api_fit.add_module(type_id=eve_base_module_id, rack=consts.Rack.mid)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_mid_module.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.module_mid)}
    # Action
    api_mid_module.change_module(mutation=eve_mutator_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_high_module.change_module(mutation=eve_mutator_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_high_module.id: (consts.ApiDetectedItemKind.module_mid, consts.ApiDetectedItemKind.module_high)}
    # Action
    api_high_module.change_module(mutation=None)
    api_mid_module.change_module(mutation=None)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_mid_module.id: (consts.ApiDetectedItemKind.module_high, consts.ApiDetectedItemKind.module_mid)}


def test_mutation_attr(client, consts):
    eve_booster_attr_id = client.mk_eve_attr(id_=consts.EveAttr.boosterness)
    eve_implant_attr_id = client.mk_eve_attr(id_=consts.EveAttr.implantness)
    eve_base_item_id = client.mk_eve_item(cat_id=consts.EveItemCat.implant, attrs={eve_booster_attr_id: 1})
    eve_mutated_item_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
        is_dynamic=True,
        attrs={eve_implant_attr_id: 1})
    eve_mutator_id = client.mk_eve_mutator(items=[([eve_base_item_id], eve_mutated_item_id)])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_module(type_id=eve_base_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_item.id: (consts.ApiDetectedItemKind.booster, consts.ApiDetectedItemKind.module_high)}
    # Action
    api_item.change_module(mutation=eve_mutator_id)
    # Verification - mutated item type is used; contribution of base item attributes is ignored
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_item.id: (consts.ApiDetectedItemKind.implant, consts.ApiDetectedItemKind.module_high)}
    # Action
    api_item.change_module(mutation=None)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_item.id: (consts.ApiDetectedItemKind.booster, consts.ApiDetectedItemKind.module_high)}


def test_no_attr_implant(client, consts):
    eve_slot_attr_id = consts.EveAttr.implantness
    eve_implant_id = client.mk_eve_item(cat_id=consts.EveItemCat.implant, attrs={eve_slot_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    # Verification - when attribute doesn't exist, item kind detection can't rely on it
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {api_implant.id: (None, consts.ApiDetectedItemKind.implant)}


def test_not_loaded(client):
    # Not loaded items are not subjects for validation
    eve_item_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_booster(type_id=eve_item_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_src_switch(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_d3 = client.mk_eve_data()
    eve_item1_id = client.alloc_item_id(datas=[eve_d1, eve_d2, eve_d3])
    client.mk_eve_skill(datas=[eve_d1], id_=eve_item1_id)
    client.mk_eve_item(datas=[eve_d2], id_=eve_item1_id, cat_id=consts.EveItemCat.charge)
    eve_item2_id = client.mk_eve_item(datas=[eve_d1, eve_d2, eve_d3], cat_id=consts.EveItemCat.drone)
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_item1_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_skill.id: (consts.ApiDetectedItemKind.charge, consts.ApiDetectedItemKind.skill)}
    # Action - kind of types which are not loaded is not known
    api_sol.change_src(data=eve_d3)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_skill.change_skill(type_id=eve_item2_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is False
    assert api_val.details.item_kind == {
        api_skill.id: (consts.ApiDetectedItemKind.drone, consts.ApiDetectedItemKind.skill)}
    # Action
    api_skill.change_skill(type_id=eve_item1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(item_kind=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
