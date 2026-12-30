from fw import approx


def test_preassign_min(client, consts):
    # Pre-assign isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.pre_assign,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect_low1 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_low2 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(-40)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.pre_assign
    assert api_mod.initial_str == approx(-40)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(-40)
    assert api_mod.affectors.one().item_id in {api_sw_effect_low1.id, api_sw_effect_low2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_preassign_max(client, consts):
    # Pre-assign isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.pre_assign,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_high1 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_sw_effect_high2 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(30)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.pre_assign
    assert api_mod.initial_str == approx(30)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(30)
    assert api_mod.affectors.one().item_id in {api_sw_effect_high1.id, api_sw_effect_high2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_premul_min(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.pre_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.pre_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.6},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.6},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.9},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 0.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(45)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.pre_mul
    assert api_sw2_mod.initial_str == approx(0.6)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(0.6)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.pre_mul
    assert api_sw4_mod.initial_str == approx(0.5)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(0.5)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_premul_max(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.pre_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.pre_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.3},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.3},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.25},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 1.2},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(234)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.pre_mul
    assert api_sw2_mod.initial_str == approx(1.3)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.3)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.pre_mul
    assert api_sw4_mod.initial_str == approx(1.2)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(1.2)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_prediv_min(client, consts):
    # Pre-division isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.pre_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.pre_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 2},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(25)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.pre_div
    assert api_sw2_mod.initial_str == approx(1.5)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.5)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.pre_div
    assert api_sw4_mod.initial_str == approx(4)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(4)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_prediv_max(client, consts):
    # Pre-division isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.pre_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.pre_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(25)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.pre_div
    assert api_sw2_mod.initial_str == approx(1.5)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.5)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.pre_div
    assert api_sw4_mod.initial_str == approx(4)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(4)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_add_min(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.mod_add,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect_low1 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_low2 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(110)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_add
    assert api_mod.initial_str == approx(-40)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(-40)
    assert api_mod.affectors.one().item_id in {api_sw_effect_low1.id, api_sw_effect_low2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_add_max(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.mod_add,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_high1 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_sw_effect_high2 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(180)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_add
    assert api_mod.initial_str == approx(30)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(30)
    assert api_mod.affectors.one().item_id in {api_sw_effect_high1.id, api_sw_effect_high2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_sub_min(client, consts):
    # Subtraction isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.mod_sub,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect_low1 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_low2 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(190)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_sub
    assert api_mod.initial_str == approx(-40)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(-40)
    assert api_mod.affectors.one().item_id in {api_sw_effect_low1.id, api_sw_effect_low2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_sub_max(client, consts):
    # Subtraction isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.mod_sub,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_high1 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_sw_effect_high2 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.mod_sub
    assert api_mod.initial_str == approx(30)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(30)
    assert api_mod.affectors.one().item_id in {api_sw_effect_high1.id, api_sw_effect_high2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postmul_min(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.6},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.6},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 0.9},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 0.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(45)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_mul
    assert api_sw2_mod.initial_str == approx(0.6)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(0.6)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_mul
    assert api_sw4_mod.initial_str == approx(0.5)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(0.5)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postmul_max(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.3},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.3},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.25},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 1.2},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(234)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_mul
    assert api_sw2_mod.initial_str == approx(1.3)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.3)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_mul
    assert api_sw4_mod.initial_str == approx(1.2)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(1.2)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postdiv_min(client, consts):
    # Post-division isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 2},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(25)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_div
    assert api_sw2_mod.initial_str == approx(1.5)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.5)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_div
    assert api_sw4_mod.initial_str == approx(4)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(4)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postdiv_max(client, consts):
    # Post-division isn't used in EVE buffs, but we check it nevertheless
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_div,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.5},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 1.4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 4},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(25)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_div
    assert api_sw2_mod.initial_str == approx(1.5)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(1.5)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_div
    assert api_sw4_mod.initial_str == approx(4)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(4)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postperc_min(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: -30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: -30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: -20},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: -50},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(52.5)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_percent
    assert api_sw2_mod.initial_str == approx(-30)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(-30)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_percent
    assert api_sw4_mod.initial_str == approx(-50)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(-50)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postperc_max(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False, stackable=False)
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect1_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect2_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect3_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.ship,
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 20},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect4_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.module,
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_buff_val_attr_id: 50},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect1_id)
    api_sw_effect2 = api_sol.add_sw_effect(type_id=eve_sw_effect2_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect3_id)
    api_sw_effect4 = api_sol.add_sw_effect(type_id=eve_sw_effect4_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - when modification value is equal, non-penalizable value should be preferred
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(292.5)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_sw2_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect2.id).one()
    assert api_sw2_mod.op == consts.ApiModOp.post_percent
    assert api_sw2_mod.initial_str == approx(30)
    assert api_sw2_mod.stacking_mult is None
    assert api_sw2_mod.applied_str == approx(30)
    assert api_sw2_mod.affectors.one().attr_id == eve_buff_val_attr_id
    api_sw4_mod = api_mods.find_by_affector_item(affector_item_id=api_sw_effect4.id).one()
    assert api_sw4_mod.op == consts.ApiModOp.post_percent
    assert api_sw4_mod.initial_str == approx(50)
    assert api_sw4_mod.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_sw4_mod.applied_str == approx(50)
    assert api_sw4_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postassign_min(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=True)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=True)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_assign,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect_low1 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_low2 = api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(-40)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_assign
    assert api_mod.initial_str == approx(-40)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(-40)
    assert api_mod.affectors.one().item_id in {api_sw_effect_low1.id, api_sw_effect_low2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_postassign_max(client, consts):
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    # Setting HiG here just to check that aggregation mode takes precedence
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value, high_is_good=False)
    eve_affectee_attr_id = client.mk_eve_attr(high_is_good=False)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_assign,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_low_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -40},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_sw_effect_high_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect_low_id)
    api_sw_effect_high1 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_sw_effect_high2 = api_sol.add_sw_effect(type_id=eve_sw_effect_high_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(30)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_assign
    assert api_mod.initial_str == approx(30)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(30)
    assert api_mod.affectors.one().item_id in {api_sw_effect_high1.id, api_sw_effect_high2.id}
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr_id


def test_different_buffs(client, consts):
    eve_buff_type_attr1_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr1_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_buff_type_attr2_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_2_id)
    eve_buff_val_attr2_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_2_value)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_id = client.mk_eve_item(
        attrs={
            eve_buff_type_attr1_id: eve_buff1_id, eve_buff_val_attr1_id: -40,
            eve_buff_type_attr2_id: eve_buff2_id, eve_buff_val_attr2_id: 30},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sw_effect = api_sol.add_sw_effect(type_id=eve_sw_effect_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification - different buffs should stack instead of overriding each other
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(117)
    api_mods = api_ship.mods[eve_affectee_attr_id]
    assert len(api_mods) == 2
    api_mod1 = api_mods.find_by_affector_attr(affector_attr_id=eve_buff_val_attr1_id).one()
    assert api_mod1.op == consts.ApiModOp.post_percent
    assert api_mod1.initial_str == approx(-40)
    assert api_mod1.stacking_mult is None
    assert api_mod1.applied_str == approx(-40)
    assert api_mod1.affectors.one().item_id == api_sw_effect.id
    assert api_mod1.affectors.one().attr_id == eve_buff_val_attr1_id
    api_mod2 = api_mods.find_by_affector_attr(affector_attr_id=eve_buff_val_attr2_id).one()
    assert api_mod2.op == consts.ApiModOp.post_percent
    assert api_mod2.initial_str == approx(30)
    assert api_mod2.stacking_mult is None
    assert api_mod2.applied_str == approx(30)
    assert api_mod2.affectors.one().item_id == api_sw_effect.id
    assert api_mod2.affectors.one().attr_id == eve_buff_val_attr2_id


def test_different_sources(client, consts):
    eve_buff_val_mult_attr_id = client.mk_eve_attr()
    eve_buff_type_attr1_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr1_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_buff_type_attr2_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_2_id)
    eve_buff_val_attr2_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_2_value)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_sw_effect_id = client.mk_eve_item(
        attrs={eve_buff_type_attr1_id: eve_buff_id, eve_buff_val_attr1_id: 4.7},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_module_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_fleet_ships, cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_item(
        attrs={eve_buff_val_attr2_id: 1.25},
        eff_ids=[eve_module_effect_id],
        defeff_id=eve_module_effect_id)
    eve_charge_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_buff_type_attr2_id,
        affectee_attr_id=eve_buff_type_attr2_id)
    eve_charge_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_buff_val_mult_attr_id,
        affectee_attr_id=eve_buff_val_attr2_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod1, eve_charge_mod2])
    eve_charge_id = client.mk_eve_item(
        attrs={eve_buff_type_attr2_id: eve_buff_id, eve_buff_val_mult_attr_id: 4},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_sol.add_sw_effect(type_id=eve_sw_effect_id)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        charge_type_id=eve_charge_id,
        state=consts.ApiModuleState.active)
    # Verification - same buff type from different sources shouldn't stack. Aggregation mode is set
    # to max, and fleet buff value is higher (1.25*4 = 5 vs 4.7), so only fleet buff is applied
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(750)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.op == consts.ApiModOp.post_mul
    assert api_mod.initial_str == approx(5)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(5)
    assert api_mod.affectors.one().item_id == api_module.id
    assert api_mod.affectors.one().attr_id == eve_buff_val_attr2_id


def test_implant(client, consts):
    # There are no such implants in EVE and likely will never be, but refine data format allows it.
    # Regular modifications of implants are combined with each other, but this should not be applied
    # to buffs, which have an aggregation mode
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_fleet_ships, cat_id=consts.EveEffCat.active)
    eve_implant1_id, eve_implant2_id = (
        client.mk_eve_implant(
            attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: buff_val},
            eff_ids=[eve_effect_id])
        for buff_val in (20, 50))
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_implant1 = api_fit.add_implant(type_id=eve_implant1_id)
    api_implant2 = api_fit.add_implant(type_id=eve_implant2_id)
    api_implant1.change_implant(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    api_implant2.change_implant(effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(150)
    api_mod = api_ship.mods[eve_affectee_attr_id].one()
    assert api_mod.initial_str == approx(50)
    assert api_mod.affectors.one().item_id == api_implant2.id
