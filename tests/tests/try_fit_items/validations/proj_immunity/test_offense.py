from fw import Muta, approx
from fw.api import ValOptions


def test_offense_src_module_tgt_ship_project_unproject(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_other_charge_id = client.mk_eve_charge(grp_id=eve_grp_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id, eve_other_charge_id],
        failing=[])
    # Action
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification - charges are projected wherever the module they are loaded into is projected
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_other_charge_id],
        failing=[eve_src_charge_id])
    # Action
    api_src_launcher.change_module(rm_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id, eve_other_charge_id],
        failing=[])


def test_offense_tgt_drone_fighter(client, consts):
    # Also check multiple projectee items
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_item(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_drone = api_tgt_fit.add_drone(type_id=eve_tgt_item_id)
    api_tgt_fighter = api_tgt_fit.add_fighter(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_drone.id, api_tgt_fighter.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])


def test_offense_buff(client, consts):
    # Use disrupt lance to apply offensive debuff
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    client.mk_eve_buff(
        id_=consts.EveBuff.remote_repair_impedance,
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_affectee_attr_id)])
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.debuff_lance,
        cat_id=consts.EveEffCat.active,
        is_offensive=True)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_affector_charge_id = client.mk_eve_charge(grp_id=eve_grp_id, eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_affectee_ship_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1, eve_affectee_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_tgt_fit = api_sol.create_fit()
    api_tgt_ship = api_tgt_fit.set_ship(type_id=eve_affectee_ship_id)
    api_src_fit = api_sol.create_fit()
    api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active, proj_item_ids=[api_tgt_ship.id])
    api_src_fit.add_module(
        type_id=eve_launcher_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_affector_charge_id,
        proj_item_ids=[api_tgt_ship.id])
    # Verification - check that effect is applied, and check that validation is passed
    api_tgt_ship.update()
    assert api_tgt_ship.attrs[eve_affectee_attr_id].modified == approx(0.5)
    assert api_tgt_ship.attrs[eve_immunity_attr_id].modified == approx(1)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_affector_charge_id],
        failing=[])


def test_offense_flag_values(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item1_id = client.mk_eve_item(attrs={eve_immunity_attr_id: -1})
    eve_tgt_item2_id = client.mk_eve_item(attrs={eve_immunity_attr_id: 0})
    eve_tgt_item3_id = client.mk_eve_item(attrs={eve_immunity_attr_id: 0.1})
    eve_tgt_item4_id = client.mk_eve_item(attrs={eve_immunity_attr_id: 50.3})
    eve_tgt_item5_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item1 = api_tgt_fit.add_drone(type_id=eve_tgt_item1_id)
    api_tgt_item2 = api_tgt_fit.add_drone(type_id=eve_tgt_item2_id)
    api_tgt_item3 = api_tgt_fit.add_drone(type_id=eve_tgt_item3_id)
    api_tgt_item4 = api_tgt_fit.add_drone(type_id=eve_tgt_item4_id)
    api_tgt_item5 = api_tgt_fit.add_drone(type_id=eve_tgt_item5_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item2.id, api_tgt_item5.id])
    # Verification - no attr or value 0 doesn't fail validation
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])
    # Action
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item1.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_src_launcher.change_module(rm_proj_item_ids=[api_tgt_item1.id], add_proj_item_ids=[api_tgt_item3.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_src_launcher.change_module(rm_proj_item_ids=[api_tgt_item3.id], add_proj_item_ids=[api_tgt_item4.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])


def test_offense_tgt_modified(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 0})
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_immunity_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_mod_item_id = client.mk_eve_item(attrs={eve_mod_attr_id: 1}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(0)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])
    # Action
    api_mod_item = api_tgt_fit.add_module(type_id=eve_mod_item_id)
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(1)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_mod_item.remove()
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(0)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])


def test_offense_tgt_mutation(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_base_item_id = client.mk_eve_item(attrs={eve_immunity_attr_id: 1})
    eve_tgt_mutated_item_id = client.mk_eve_item(is_dynamic=True, attrs={eve_immunity_attr_id: 0})
    eve_tgt_mutator_id = client.mk_eve_mutator(
        items=[([eve_tgt_base_item_id], eve_tgt_mutated_item_id)],
        attrs={eve_immunity_attr_id: (0, 2)})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.add_drone(type_id=eve_tgt_base_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(1)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_tgt_item.change_drone(mutation=eve_tgt_mutator_id)
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(1)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_tgt_item.change_drone(mutation={eve_immunity_attr_id: Muta.roll_to_api(val=0)})
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(0)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])
    # Action
    api_tgt_item.change_drone(mutation={eve_immunity_attr_id: Muta.roll_to_api(val=0.1)})
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(0.2)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])
    # Action
    api_tgt_item.change_drone(mutation=None)
    # Verification
    assert api_tgt_item.update().attrs[eve_immunity_attr_id].modified == approx(1)
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[],
        failing=[eve_src_charge_id])


def test_offense_no_attr(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = consts.EveAttr.disallow_offensive_modifiers
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification - if attribute cannot be found, the validation passes regardless of defined value
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])


def test_offense_criterion_no_modifiers(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True)
    eve_src_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge1_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect1_id],
        defeff_id=eve_src_effect1_id)
    eve_src_charge2_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect2_id],
        defeff_id=eve_src_effect2_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge1_id],
        failing=[eve_src_charge2_id])


def test_offense_criterion_not_offense(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect1_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_offensive=False,
        mod_info=[eve_src_mod])
    eve_src_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge1_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect1_id],
        defeff_id=eve_src_effect1_id)
    eve_src_charge2_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect2_id],
        defeff_id=eve_src_effect2_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge1_id],
        failing=[eve_src_charge2_id])


def test_offense_criterion_effect_cat(client, consts):
    # Only targeted effects are subject for the validation
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_effect1_id = client.mk_eve_effect(
        # AoE web just to enforce effect have some buffs, to let it go through generic projection
        # filters and reach validation service
        id_=consts.EveEffect.doomsday_aoe_web,
        cat_id=consts.EveEffCat.active,
        is_offensive=True,
        mod_info=[eve_src_mod])
    eve_src_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_offensive=True, mod_info=[eve_src_mod])
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge1_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect1_id],
        defeff_id=eve_src_effect1_id)
    eve_src_charge2_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect2_id],
        defeff_id=eve_src_effect2_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge1_id],
        failing=[eve_src_charge2_id])


def test_assist(client, consts):
    # Check different disallow-vs-ewar-immune flag values here too
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_assistance=True, is_offensive=False)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge1_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: -1},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_src_charge2_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 0},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_src_charge3_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 0.1},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_src_charge4_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 50.3},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_src_charge5_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge1_id, eve_src_charge2_id, eve_src_charge3_id, eve_src_charge4_id, eve_src_charge5_id],
        failing=[])
    # Action
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge2_id, eve_src_charge5_id],
        failing=[eve_src_charge1_id, eve_src_charge3_id, eve_src_charge4_id])


def test_assist_switch_src_type_id(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_assistance=True, is_offensive=False)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge1_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_src_charge2_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 0},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge2_id],
        failing=[eve_src_charge1_id])


def test_assist_no_attr(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = consts.EveAttr.disallow_vs_ew_immune_tgt
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, is_assistance=True, is_offensive=False)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_effect_id],
        defeff_id=eve_src_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification - when attribute disallowing to use assistance vs offense-mod-immune target can't
    # be found, assume assistance can be applied to such target
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_charge_id],
        failing=[])


def test_known_failures(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_offense_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_offensive=True,
        mod_info=[eve_src_mod])
    eve_src_assist_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_assistance=True,
        is_offensive=False)
    eve_launcher1_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_launcher2_id = client.mk_eve_item(eff_ids=[eve_launcher_effect_id], defeff_id=eve_launcher_effect_id)
    eve_src_offense_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_offense_effect_id],
        defeff_id=eve_src_offense_effect_id)
    eve_src_assist_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_assist_effect_id],
        defeff_id=eve_src_assist_effect_id)
    eve_other_charge_id = client.mk_eve_charge(grp_id=eve_grp_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_fit = api_sol.create_fit()
    api_src_fit.add_module(
        type_id=eve_launcher1_id,
        state=consts.ApiModuleState.active,
        proj_item_ids=[api_tgt_item.id])
    api_src_offense = api_src_fit.add_module(
        type_id=eve_launcher2_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_src_offense_charge_id,
        proj_item_ids=[api_tgt_item.id])
    api_src_assist = api_src_fit.add_module(
        type_id=eve_launcher2_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_src_assist_charge_id,
        proj_item_ids=[api_tgt_item.id])
    # Verification - charges are tried only in modules with capacity, so they can't replace the
    # failing charges
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=[api_src_offense.charge.id]),
        passing=[],
        failing=[eve_other_charge_id, eve_src_offense_charge_id, eve_src_assist_charge_id])
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=[api_src_assist.charge.id]),
        passing=[],
        failing=[eve_other_charge_id, eve_src_offense_charge_id, eve_src_assist_charge_id])
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=[api_src_offense.charge.id, api_src_assist.charge.id]),
        passing=[eve_other_charge_id],
        failing=[eve_src_offense_charge_id, eve_src_assist_charge_id])


def test_ignore_current_fails(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_offense_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_offensive=True,
        mod_info=[eve_src_mod])
    eve_src_assist_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_assistance=True,
        is_offensive=False)
    eve_launcher1_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_launcher2_id = client.mk_eve_item(eff_ids=[eve_launcher_effect_id], defeff_id=eve_launcher_effect_id)
    eve_src_offense_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_offense_effect_id],
        defeff_id=eve_src_offense_effect_id)
    eve_src_assist_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_assist_effect_id],
        defeff_id=eve_src_assist_effect_id)
    eve_other_charge_id = client.mk_eve_charge(grp_id=eve_grp_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_fit = api_sol.create_fit()
    api_src_fit.add_module(
        type_id=eve_launcher1_id,
        state=consts.ApiModuleState.active,
        proj_item_ids=[api_tgt_item.id])
    api_src_fit.add_module(
        type_id=eve_launcher2_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_src_offense_charge_id,
        proj_item_ids=[api_tgt_item.id])
    api_src_fit.add_module(
        type_id=eve_launcher2_id,
        state=consts.ApiModuleState.active,
        charge_type_id=eve_src_assist_charge_id,
        proj_item_ids=[api_tgt_item.id])
    # Verification - items failing before the try are known failures of the validation
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        ignore_current_fails=True,
        passing=[eve_other_charge_id],
        failing=[eve_src_offense_charge_id, eve_src_assist_charge_id])


def test_assist_immunity(client, consts):
    # Check that target flagged as assist immune doesn't trigger this validation, for both offensive
    # effects with modifiers, and assistive effects which shouldn't be used against offense immune
    # targets
    eve_grp_id = client.mk_eve_charge_group()
    eve_immunity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_assistance)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_offense_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_offensive=True,
        mod_info=[eve_src_mod])
    eve_src_assist_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_assistance=True,
        is_offensive=False)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_offense_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_offense_effect_id],
        defeff_id=eve_src_offense_effect_id)
    eve_src_assist_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_assist_effect_id],
        defeff_id=eve_src_assist_effect_id)
    eve_tgt_item_id = client.mk_eve_ship(attrs={eve_immunity_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_offense_charge_id, eve_src_assist_charge_id],
        failing=[])


def test_not_loaded_tgt(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    client.mk_eve_attr(id_=consts.EveAttr.disallow_offensive_modifiers)
    eve_assist_attr_id = client.mk_eve_attr(id_=consts.EveAttr.disallow_vs_ew_immune_tgt)
    eve_effect_attr_id = client.mk_eve_attr()
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_launcher_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.activates_charge,
        cat_id=consts.EveEffCat.active)
    eve_src_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_effect_attr_id,
        affectee_attr_id=eve_effect_attr_id)
    eve_src_offense_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_offensive=True,
        mod_info=[eve_src_mod])
    eve_src_assist_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.target,
        is_assistance=True,
        is_offensive=False)
    eve_launcher_id = client.mk_eve_item(
        attrs={eve_group_attr_id: eve_grp_id, eve_capacity_attr_id: 1},
        eff_ids=[eve_launcher_effect_id],
        defeff_id=eve_launcher_effect_id)
    eve_src_offense_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        eff_ids=[eve_src_offense_effect_id],
        defeff_id=eve_src_offense_effect_id)
    eve_src_assist_charge_id = client.mk_eve_charge(
        grp_id=eve_grp_id,
        attrs={eve_assist_attr_id: 1},
        eff_ids=[eve_src_assist_effect_id],
        defeff_id=eve_src_assist_effect_id)
    eve_tgt_item_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_src_fit = api_sol.create_fit()
    api_src_launcher = api_src_fit.add_module(type_id=eve_launcher_id, state=consts.ApiModuleState.active)
    api_tgt_fit = api_sol.create_fit()
    api_tgt_item = api_tgt_fit.set_ship(type_id=eve_tgt_item_id)
    api_src_launcher.change_module(add_proj_item_ids=[api_tgt_item.id])
    # Verification
    api_src_fit.check_try_fit_items(
        val_options=ValOptions(offense_immunity=True),
        passing=[eve_src_offense_charge_id, eve_src_assist_charge_id],
        failing=[])
