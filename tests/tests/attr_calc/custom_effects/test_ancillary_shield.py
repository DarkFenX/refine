from fw import approx, check_no_field


def test_local_asb(client, consts):
    # Check that cap charge changes cap use of local ancillary booster
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_asb_effect_id = client.mk_eve_effect(id_=consts.EveEffect.fueled_shield_boosting)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_asb_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_asb_effect_id])
    eve_charge_item_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_affector_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_asb_item = api_fit.add_module(type_id=eve_asb_item_id, rack=consts.Rack.mid, charge_type_id=eve_charge_item_id)
    # Verification
    api_asb_item.update()
    assert api_asb_item.attrs[eve_affectee_attr_id].base == approx(100)
    assert api_asb_item.attrs[eve_affectee_attr_id].modified == approx(0)
    api_mod = api_asb_item.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_percent
    assert api_mod.initial_str == approx(-100)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(-100)
    assert api_mod.affectors.one().item_id == api_asb_item.charge.id
    assert api_mod.affectors.one().attr_id == eve_affector_attr_id


def test_remote_asb(client, consts):
    # Check that cap charge changes cap use of remote ancillary booster
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_asb_effect_id = client.mk_eve_effect(id_=consts.EveEffect.ship_mod_ancillary_remote_shield_booster)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_asb_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_asb_effect_id])
    eve_charge_item_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_affector_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_asb_item = api_fit.add_module(type_id=eve_asb_item_id, rack=consts.Rack.high, charge_type_id=eve_charge_item_id)
    # Verification
    assert api_asb_item.update().attrs[eve_affectee_attr_id].modified == approx(0)


def test_charge_switch(client, consts):
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_asb_effect_id = client.mk_eve_effect(id_=consts.EveEffect.fueled_shield_boosting)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_asb_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_asb_effect_id])
    eve_charge_item_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_affector_attr_id: -100},
        eff_ids=[eve_charge_effect_id])
    eve_other_item_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_asb_item = api_fit.add_module(type_id=eve_asb_item_id, rack=consts.Rack.mid)
    # Verification
    api_asb_item.update()
    assert api_asb_item.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_asb_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_asb_item.change_module(charge_type_id=eve_charge_item_id)
    # Verification
    api_asb_item.update()
    assert api_asb_item.attrs[eve_affectee_attr_id].modified == approx(0)
    assert len(api_asb_item.mods[eve_affectee_attr_id]) == 1
    # Action
    api_asb_item.charge.change_charge(type_id=eve_other_item_id)
    # Verification
    api_asb_item.update()
    assert api_asb_item.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_asb_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_asb_item.charge.change_charge(type_id=eve_charge_item_id)
    # Verification
    assert api_asb_item.update().attrs[eve_affectee_attr_id].modified == approx(0)
    # Action
    api_asb_item.change_module(charge_type_id=None)
    # Verification
    api_asb_item.update()
    assert api_asb_item.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_asb_item.mods  # ruff:ignore[useless-expression]


def test_bonus_change(client, consts):
    # Partial bonus never happens in EVE, but the lib should handle it, as well as its changes
    eve_ship_id = client.mk_eve_ship()
    eve_mod_affector_attr_id = client.mk_eve_attr()
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cap_need_bonus)
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacitor_need)
    eve_asb_effect_id = client.mk_eve_effect(id_=consts.EveEffect.fueled_shield_boosting)
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_asb_item_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_asb_effect_id])
    eve_charge_item_id = client.mk_eve_item(
        grp_id=consts.EveItemGrp.capacitor_booster_charge,
        attrs={eve_affector_attr_id: -40},
        eff_ids=[eve_charge_effect_id])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_affector_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_mod_item_id = client.mk_eve_item(attrs={eve_mod_affector_attr_id: 50}, eff_ids=[eve_mod_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_asb_item = api_fit.add_module(type_id=eve_asb_item_id, rack=consts.Rack.mid, charge_type_id=eve_charge_item_id)
    # Verification
    assert api_asb_item.update().attrs[eve_affectee_attr_id].modified == approx(60)
    # Action
    api_mod_item = api_fit.add_rig(type_id=eve_mod_item_id)
    # Verification
    assert api_asb_item.update().attrs[eve_affectee_attr_id].modified == approx(40)
    # Action
    api_mod_item.remove()
    # Verification
    assert api_asb_item.update().attrs[eve_affectee_attr_id].modified == approx(60)
