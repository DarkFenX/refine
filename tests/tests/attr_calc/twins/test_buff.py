from fw import approx


def test_fleet_buff_id(client, consts):
    # Equal modules share values and apply the same fleet buff. A rig changes the buff ID on both of
    # them, which has to regenerate buff modifiers of both, otherwise the old buff stays on the ship
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_assign_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr1_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr2_id)])
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_assign_attr_id,
        affectee_attr_id=eve_buff_type_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_assign_attr_id: eve_buff2_id}, eff_ids=[eve_rig_effect_id])
    eve_module_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.buff_fleet_ships,
        cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 5},
        eff_ids=[eve_module_effect_id],
        defeff_id=eve_module_effect_id)
    # Holds buff so it does not get cleaned up
    client.mk_eve_item(attrs={eve_buff_type_attr_id: eve_buff2_id})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr1_id: 7.5, eve_affectee_attr2_id: 7.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff1_id)
    assert api_module2.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff1_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    assert api_module1.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff2_id)
    assert api_module2.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff2_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(37.5)
    # Action
    api_rig.remove()
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action - the second module stops its effect, which separates it from the first one
    api_module2.change_module(state=consts.ApiModuleState.online)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(37.5)
    # Action
    api_module2.change_module(state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff2_id)
    assert api_module2.update().attrs[eve_buff_type_attr_id].modified == approx(eve_buff2_id)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(37.5)
    # Action
    api_rig.remove()
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)


def test_fleet_buff_charge(client, consts):
    # Equal modules with equal charges share values and apply the same fleet buff. Only the
    # strongest buff applies, so the buff value goes down to show a stale higher value; then one
    # module gets another charge, which separates it while its buff keeps running
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_mult_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr1_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr2_id)])
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_buff_val_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_module_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.buff_fleet_ships,
        cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_item(
        attrs={eve_buff_val_attr_id: 1.25},
        eff_ids=[eve_module_effect_id],
        defeff_id=eve_module_effect_id,
        srqs={eve_srq_id: 1})
    eve_charge_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_buff_type_attr_id,
        affectee_attr_id=eve_buff_type_attr_id)
    eve_charge_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_mult_attr_id,
        affectee_attr_id=eve_buff_val_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod1, eve_charge_mod2])
    eve_charge1_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_mult_attr_id: 4},
        eff_ids=[eve_charge_effect_id])
    eve_charge2_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff2_id, eve_mult_attr_id: 8},
        eff_ids=[eve_charge_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr1_id: 7.5, eve_affectee_attr2_id: 7.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge1_id)
    api_module2 = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    assert api_module2.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action
    api_module2.change_module(charge_type_id=eve_charge2_id)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(75)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_module1.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    assert api_module2.update().attrs[eve_buff_val_attr_id].modified == approx(20)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(150)
    # Action
    api_module2.change_module(charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    assert api_module2.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_ship.attrs[eve_affectee_attr2_id].modified == approx(7.5)


def test_targeted_buff(client, consts):
    # Equal modules share values and project the same buff onto different ships. The buff value and
    # then the buff ID change on both modules at once, and each change has to reach both ships
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_assign_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_buff1_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr1_id)])
    eve_buff2_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.max,
        op=consts.EveBuffOp.post_mul,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr2_id)])
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_buff_val_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_assign_attr_id,
        affectee_attr_id=eve_buff_type_attr_id)
    eve_rig_effect_id = client.mk_eve_effect(mod_info=[eve_rig_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_assign_attr_id: eve_buff2_id}, eff_ids=[eve_rig_effect_id])
    eve_module_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_ships, cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff1_id, eve_buff_val_attr_id: 5},
        eff_ids=[eve_module_effect_id],
        defeff_id=eve_module_effect_id,
        srqs={eve_srq_id: 1})
    # Holds buff so it does not get cleaned up
    client.mk_eve_item(attrs={eve_buff_type_attr_id: eve_buff2_id})
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr1_id: 7.5, eve_affectee_attr2_id: 7.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_tgt_fit1 = api_sol.create_fit()
    api_tgt_ship1 = api_tgt_fit1.set_ship(type_id=eve_ship_id)
    api_tgt_fit2 = api_sol.create_fit()
    api_tgt_ship2 = api_tgt_fit2.set_ship(type_id=eve_ship_id)
    api_module1.change_module(add_proj_item_ids=[api_tgt_ship1.id])
    api_module2.change_module(add_proj_item_ids=[api_tgt_ship2.id])
    # Verification
    assert api_module1.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    assert api_module2.update().attrs[eve_buff_val_attr_id].modified == approx(10)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr1_id].modified == approx(75)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr1_id].modified == approx(37.5)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_tgt_ship1.update()
    assert api_tgt_ship1.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_tgt_ship1.attrs[eve_affectee_attr2_id].modified == approx(37.5)
    api_tgt_ship2.update()
    assert api_tgt_ship2.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_tgt_ship2.attrs[eve_affectee_attr2_id].modified == approx(37.5)
    # Action - the second module stops its effect, which separates it from the first one
    api_module2.change_module(state=consts.ApiModuleState.online)
    api_rig.remove()
    # Verification
    api_tgt_ship1.update()
    assert api_tgt_ship1.attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_tgt_ship1.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    api_tgt_ship2.update()
    assert api_tgt_ship2.attrs[eve_affectee_attr1_id].modified == approx(7.5)
    assert api_tgt_ship2.attrs[eve_affectee_attr2_id].modified == approx(7.5)
    # Action
    api_module2.change_module(state=consts.ApiModuleState.active)
    # Verification
    assert api_module1.update().attrs[eve_buff_val_attr_id].modified == approx(5)
    assert api_module2.update().attrs[eve_buff_val_attr_id].modified == approx(5)
    assert api_tgt_ship1.update().attrs[eve_affectee_attr1_id].modified == approx(37.5)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr1_id].modified == approx(37.5)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_tgt_ship1.update().attrs[eve_affectee_attr1_id].modified == approx(75)
    assert api_tgt_ship2.update().attrs[eve_affectee_attr1_id].modified == approx(75)
