from fw import approx


def test_affected(client, consts):
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_implant(type_id=eve_affector_item_id)
    api_affectee_item = api_fit.add_rig(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(120)


def test_affected_charge(client, consts):
    # As of 2025-03-21, jackdaw missile dmg bonus is implemented using location-skillreq filter
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_div,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item()
    eve_charge_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 83}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affector_attr_id: 0.75}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    assert api_module.update().charge.attrs[eve_affectee_attr_id].modified == approx(110.666667)


def test_unaffected_other_location(client, consts):
    # Check that entities from other locations are not affected
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_struct_id = client.mk_eve_struct()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_struct_id)
    api_fit.add_implant(type_id=eve_affector_item_id)
    api_affectee_item = api_fit.add_rig(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_unaffected_other_skillreq(client, consts):
    # Check that entities which don't have needed skill requirement are not affected
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_rig(type_id=eve_affector_item_id)
    api_affectee_item = api_fit.add_rig(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_unaffected_other_fit(client, consts):
    # Check that local modifications are not carried over to another fit
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_affector_item_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit2 = api_sol.create_fit()
    api_fit1.set_ship(type_id=eve_ship_id)
    api_fit2.set_ship(type_id=eve_ship_id)
    api_fit1.add_implant(type_id=eve_affector_item_id)
    api_affectee_item = api_fit2.add_rig(type_id=eve_affectee_item_id)
    assert api_affectee_item.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_propagation(client, consts):
    # Check that changes to attribute value which is source of modification are propagated to target
    eve_srq_id = client.mk_eve_item()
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
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_middle_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_middle_effect_id = client.mk_eve_effect(mod_info=[eve_middle_mod])
    eve_middle_implant_id = client.mk_eve_item(attrs={eve_middle_attr_id: 20}, eff_ids=[eve_middle_effect_id])
    eve_middle_rig_id = client.mk_eve_item(attrs={eve_middle_attr_id: 50}, eff_ids=[eve_middle_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship()
    eve_struct_id = client.mk_eve_struct()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_middle_implant_id)
    api_fit.add_rig(type_id=eve_middle_rig_id)
    api_root = api_fit.set_ship(type_id=eve_ship_id)
    api_affectee = api_fit.add_rig(type_id=eve_affectee_item_id)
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
    api_root.change_ship(type_id=eve_struct_id)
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


def test_skill(client, consts):
    # Skills do not register their modifiers, what they affect is looked up in shared data. The same
    # rules have to be followed there
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_module1_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq1_id: 1})
    eve_module2_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    eve_struct_id = client.mk_eve_struct()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_other_fit = api_sol.create_fit()
    api_other_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id)
    api_module2 = api_fit.add_module(type_id=eve_module2_id)
    api_other_module = api_other_fit.add_module(type_id=eve_module1_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_other_module.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_ship.change_ship(type_id=eve_struct_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_ship.change_ship(type_id=eve_ship_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_ship.remove()
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.remove()
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_replace_root(client, consts):
    # Modifiers which target items on ship location shouldn't apply when ship isn't set. Structure is
    # a ship for the rig, but not for the implant
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship()
    eve_struct_id = client.mk_eve_struct()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_implant_id)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    api_root = api_fit.set_ship(type_id=eve_ship_id)
    api_affectee = api_fit.add_rig(type_id=eve_affectee_item_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_root = api_fit.set_ship(type_id=eve_struct_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_root.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_rig.remove()
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(120)


def setup_switch_type_id_root_test(*, client, consts):
    # Structure is a ship for the rig, but not for the implant
    eve_srq_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_implant_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_affectee_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, srqs={eve_srq_id: 1})
    eve_root_ship_id = client.mk_eve_ship()
    eve_root_struct_id = client.mk_eve_struct()
    eve_root_unknown_id = client.mk_eve_item()
    eve_root_not_loaded_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    api_affectee = api_fit.add_rig(type_id=eve_affectee_item_id)
    return (
        eve_affectee_attr_id,
        eve_root_ship_id,
        eve_root_struct_id,
        eve_root_unknown_id,
        eve_root_not_loaded_id,
        api_fit,
        api_implant,
        api_rig,
        api_affectee)


def test_switch_type_id_root_ship_to_struct_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     eve_root_struct_id,
     _,
     _,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_struct_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_root_ship_to_unknown_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     eve_root_unknown_id,
     _,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_unknown_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_root_ship_to_not_loaded_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     _,
     eve_root_not_loaded_id,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_root.change_ship(type_id=eve_root_not_loaded_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_root_struct_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     eve_root_struct_id,
     _,
     _,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_struct_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_root_unknown_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     eve_root_unknown_id,
     _,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_unknown_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_type_id_root_not_loaded_to_ship_remove(client, consts):
    (eve_affectee_attr_id,
     eve_root_ship_id,
     _,
     _,
     eve_root_not_loaded_id,
     api_fit,
     api_implant,
     api_rig,
     api_affectee) = setup_switch_type_id_root_test(client=client, consts=consts)
    api_root = api_fit.set_ship(type_id=eve_root_not_loaded_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_root.change_ship(type_id=eve_root_ship_id)
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(180)
    # Action
    api_implant.remove()
    api_rig.remove()
    # Verification
    assert api_affectee.update().attrs[eve_affectee_attr_id].modified == approx(100)


def test_switch_src_to_struct(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_srq_id = client.mk_eve_item(datas=[eve_d1, eve_d2])
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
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
    eve_affectee_id = client.mk_eve_item(
        datas=[eve_d1, eve_d2],
        attrs={eve_affectee_attr_id: 100},
        srqs={eve_srq_id: 1})
    eve_root_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_ship(datas=[eve_d1], id_=eve_root_id)
    client.mk_eve_struct(datas=[eve_d2], id_=eve_root_id)
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_implant_id)
    api_fit.add_rig(type_id=eve_rig_id)
    api_fit.set_ship(type_id=eve_root_id)
    api_affectee = api_fit.add_rig(type_id=eve_affectee_id)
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
