from fw import approx, check_no_field


def test_affected(client, consts):
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_affectee_item = api_fit.set_ship(type_id=eve_affectee_item_id)
    api_fit.add_rig(type_id=eve_affector_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(120)


def test_affected_struct(client, consts):
    # Structure is a ship for its own modifiers, and for modifiers of everything fitted to it: many
    # structure modules and rigs (e.g. Standup Signal Amplifier) rely on it. For other items, ship
    # is just a ship. Tested on Tranquility on 2026-12-29 on a Fortizar under control: neither of
    # Standard X-Instinct, Standard Mindflood, or Capacitor Management change it
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_struct_id = client.mk_eve_struct(
        attrs={eve_affector_attr_id: 1, eve_affectee_attr_id: 100},
        eff_ids=[eve_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affector_attr_id: 2}, eff_ids=[eve_effect_id])
    eve_charge_id = client.mk_eve_item(attrs={eve_affector_attr_id: 4}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 8}, eff_ids=[eve_effect_id])
    eve_service_id = client.mk_eve_item(attrs={eve_affector_attr_id: 16}, eff_ids=[eve_effect_id])
    eve_subsystem_id = client.mk_eve_item(attrs={eve_affector_attr_id: 32}, eff_ids=[eve_effect_id])
    eve_stance_id = client.mk_eve_item(attrs={eve_affector_attr_id: 64}, eff_ids=[eve_effect_id])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 1000}, eff_ids=[eve_effect_id])
    eve_other_id = client.mk_eve_item(attrs={eve_affector_attr_id: 1000}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_struct = api_fit.set_ship(type_id=eve_struct_id)
    api_fit.set_character(type_id=eve_other_id)
    api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_implant(type_id=eve_other_id)
    api_fit.add_booster(type_id=eve_other_id)
    api_fit.add_drone(type_id=eve_other_id)
    api_fit.add_fighter(type_id=eve_other_id)
    # Verification
    assert api_struct.update().attrs[eve_affectee_attr_id].modified == approx(101)
    # Action
    api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    api_fit.add_rig(type_id=eve_rig_id)
    api_fit.add_service(type_id=eve_service_id)
    api_fit.add_subsystem(type_id=eve_subsystem_id)
    api_fit.set_stance(type_id=eve_stance_id)
    # Verification
    assert api_struct.update().attrs[eve_affectee_attr_id].modified == approx(227)


def test_unaffected_other_location(client, consts):
    # Make sure "top" entities described by other locations are not affected
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_struct(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_affector_item_id)
    api_affectee_item = api_fit.set_ship(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_unaffected_child(client, consts):
    # Check that items (in this case rig) are not affected if they belong to location even if its
    # "owner" (in this case ship) is affected
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_rig(type_id=eve_affector_item_id)
    api_affectee_item = api_fit.add_rig(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_unaffected_other_fit(client, consts):
    # Check that local modifications are not carried over to another fit
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit2 = api_sol.create_fit()
    api_fit1.add_rig(type_id=eve_affector_item_id)
    api_affectee_item = api_fit2.set_ship(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_propagation(client, consts):
    # Check that changes to attribute value which is source of modification are propagated to target
    eve_affector_attr_id = client.mk_eve_attr()
    eve_middle_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_affector_mods = [
        client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=loc,
            op=consts.EveModOp.post_mul,
            affector_attr_id=eve_affector_attr_id,
            affectee_attr_id=eve_middle_attr_id)
        for loc in (consts.EveModLoc.char, consts.EveModLoc.ship)]
    eve_affector_effect_id = client.mk_eve_effect(mod_info=eve_affector_mods)
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 2}, eff_ids=[eve_affector_effect_id])
    eve_middle_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_middle_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_middle_effect_id = client.mk_eve_effect(mod_info=[eve_middle_mod])
    eve_middle_implant_id = client.mk_eve_item(attrs={eve_middle_attr_id: 20}, eff_ids=[eve_middle_effect_id])
    eve_middle_rig_id = client.mk_eve_item(attrs={eve_middle_attr_id: 50}, eff_ids=[eve_middle_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    eve_struct_id = client.mk_eve_struct(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_middle_implant_id)
    api_fit.add_rig(type_id=eve_middle_rig_id)
    api_affectee = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_affector = api_fit.add_rig(type_id=eve_affector_item_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(280)
    # Action
    api_affector.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action - structure is a ship for the rig, but not for the implant
    api_affectee.change_ship(type_id=eve_struct_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_affector = api_fit.add_rig(type_id=eve_affector_item_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(200)
    # Action
    api_affector.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)


def test_replace_root(client, consts):
    # Structure is a ship for the rig, but not for the implant
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_root_ship1_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    eve_root_ship2_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 50})
    eve_root_struct_id = client.mk_eve_struct(attrs={eve_affectee_attr_id: 10})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_root = api_fit.set_ship(type_id=eve_root_ship1_id)
    api_fit.add_implant(type_id=eve_implant_id)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root = api_fit.set_ship(type_id=eve_root_ship2_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(90)
    # Action
    api_root = api_fit.set_ship(type_id=eve_root_struct_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(15)
    # Action
    api_root.remove()
    api_rig.remove()
    api_root = api_fit.set_ship(type_id=eve_root_ship1_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(120)


def setup_switch_type_id_test(*, client, consts):
    # Structure is a ship for the rig, but not for the implant
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_root_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    eve_root_struct_id = client.mk_eve_struct(attrs={eve_affectee_attr_id: 50})
    eve_root_unknown_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 25})
    eve_root_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    return (
        eve_affectee_attr_id,
        eve_root_ship_id,
        eve_root_struct_id,
        eve_root_unknown_id,
        eve_root_not_loaded_id,
        api_fit,
        api_implant,
        api_rig)


def test_switch_type_id_ship_to_struct_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     eve_root_struct_id,
     _,
     _,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_struct_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(75)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(50)


def test_switch_type_id_ship_to_unknown_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     eve_root_unknown_id,
     _,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_unknown_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(25)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(25)


def test_switch_type_id_ship_to_not_loaded_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     _,
     eve_root_not_loaded_id,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_not_loaded_id)
    # Verification
    api_root.update()
    with check_no_field():
        api_root.attrs  # ruff:ignore[useless-expression]
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    api_root.update()
    with check_no_field():
        api_root.attrs  # ruff:ignore[useless-expression]


def test_switch_type_id_struct_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     eve_root_struct_id,
     _,
     _,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_struct_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(75)
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_unknown_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     eve_root_unknown_id,
     _,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_unknown_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(25)
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_not_loaded_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     _,
     eve_root_not_loaded_id,
     api_fit,
     api_implant,
     api_rig) = setup_switch_type_id_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_not_loaded_id)
    # Verification
    api_root.update()
    with check_no_field():
        api_root.attrs  # ruff:ignore[useless-expression]
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_root.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_src_to_struct(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(datas=[eve_d1, eve_d2], mod_info=[eve_mod])
    eve_implant_id = client.mk_eve_item(
        datas=[eve_d1, eve_d2],
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(
        datas=[eve_d1, eve_d2],
        attrs={eve_affector_attr_id: 50},
        eff_ids=[eve_effect_id])
    eve_root_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_ship(datas=[eve_d1], id_=eve_root_id, attrs={eve_affectee_attr_id: 100})
    client.mk_eve_struct(datas=[eve_d2], id_=eve_root_id, attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_affectee = api_fit.set_ship(type_id=eve_root_id)
    api_fit.add_implant(type_id=eve_implant_id)
    api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
