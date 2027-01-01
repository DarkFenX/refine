from fw import approx, check_no_field
from fw.api import FitStatsOptions, ItemStatsOptions, StatsOptionAlignTime


def test_ship_modified_mass(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: 500000}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(4.657949), 5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(4.657949), 5)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(6.87602), 7)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(6.87602), 7)
    # Action
    api_rig.remove()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(4.657949), 5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(4.657949), 5)


def test_ship_modified_agility(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_agility_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_mod_attr_id: -20}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(4.657949), 5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(4.657949), 5)
    # Action
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(3.726359), 4)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(3.726359), 4)
    # Action
    api_rig.remove()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(4.657949), 5)
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time.one() == (approx(4.657949), 5)


def test_ship_increasers(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_agility_mod_attr_id = client.mk_eve_attr()
    eve_mass_mod_attr_id = client.mk_eve_attr()
    eve_agility_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_agility_mod_attr_id,
        affectee_attr_id=eve_agility_attr_id)
    eve_mass_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_mass_mod_attr_id,
        affectee_attr_id=eve_mass_attr_id)
    eve_online_effect_id = client.mk_eve_online_effect()
    eve_agility_online_effect_id = client.mk_eve_effect(
        cat_id=consts.EveEffCat.online, mod_info=[eve_agility_mod])
    eve_mass_online_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.online, mod_info=[eve_mass_mod])
    eve_mass_active_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, mod_info=[eve_mass_mod])
    # Increases just mass
    eve_module1_id = client.mk_eve_item(
        attrs={eve_mass_mod_attr_id: 250000},
        eff_ids=[eve_mass_online_effect_id, eve_online_effect_id])
    # Increases both, mass only when it is active
    eve_module2_id = client.mk_eve_item(
        attrs={eve_agility_mod_attr_id: 10, eve_mass_mod_attr_id: 500000},
        eff_ids=[eve_agility_online_effect_id, eve_mass_active_effect_id, eve_online_effect_id],
        defeff_id=eve_mass_active_effect_id)
    # Lowers align time, so it is never switched
    eve_module3_id = client.mk_eve_item(
        attrs={eve_agility_mod_attr_id: -20},
        eff_ids=[eve_agility_online_effect_id, eve_online_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3, eve_mass_attr_id: 1000000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    api_module3 = api_fit.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.online)
    # Verification
    api_options = [
        StatsOptionAlignTime(),
        StatsOptionAlignTime(increasers=consts.ApiCtlAffectors.offline),
        StatsOptionAlignTime(increasers=consts.ApiCtlAffectors.deactivate),
        StatsOptionAlignTime(increasers=consts.ApiCtlAffectors.unmodified)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=api_options))
    assert api_fit_stats.align_time == [
        (approx(6.40468), 7),
        (approx(3.327106), 4),
        (approx(4.574771), 5),
        (approx(6.40468), 7)]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=api_options))
    assert api_ship_stats.align_time == [
        (approx(6.40468), 7),
        (approx(3.327106), 4),
        (approx(4.574771), 5),
        (approx(6.40468), 7)]
    # Verification - module states are restored after stats are fetched
    assert api_module1.update().state == consts.ApiModuleState.online
    assert api_module2.update().state == consts.ApiModuleState.active
    assert api_module3.update().state == consts.ApiModuleState.online
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time.one() == (approx(6.40468), 7)


def test_ship_value_mass(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_ship1_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 0})
    eve_ship2_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3.2})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None
    # Action
    api_ship.change_ship(type_id=eve_ship2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None


def test_ship_value_agility(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_ship1_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 0, eve_mass_attr_id: 1050000})
    eve_ship2_id = client.mk_eve_ship(attrs={eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship1_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None
    # Action
    api_ship.change_ship(type_id=eve_ship2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None


def test_ship_absent(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.agility)
    client.mk_eve_attr(id_=consts.EveAttr.mass)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None


def test_ship_not_loaded(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.agility)
    client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_ship_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None


def test_struct(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_struct_id = client.mk_eve_struct(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_struct_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=True))
    assert api_fit_stats.align_time is None
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_ship_stats.align_time is None


def test_drone_modified_agility(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_agility_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_fw_effect_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -50},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_drone_id = client.mk_eve_drone(attrs={eve_agility_attr_id: 100, eve_mass_attr_id: 10000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_drone = api_fit.add_drone(type_id=eve_drone_id)
    # Verification
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_drone_stats.align_time.one() == (approx(1.386294), 2)
    # Action
    api_fw_effect = api_fit.add_fw_effect(type_id=eve_fw_effect_id)
    # Verification
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_drone_stats.align_time.one() == (approx(0.6931472), 1)
    # Action
    api_fw_effect.remove()
    # Verification
    api_drone_stats = api_drone.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_drone_stats.align_time.one() == (approx(1.386294), 2)


def test_fighter_modified_agility(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_max_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_buff_type_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_id)
    eve_buff_val_attr_id = client.mk_eve_attr(id_=consts.EveAttr.warfare_buff_1_value)
    eve_buff_id = client.mk_eve_buff(
        aggr_mode=consts.EveBuffAggrMode.min,
        op=consts.EveBuffOp.post_percent,
        item_mods=[client.mk_eve_buff_mod(attr_id=eve_agility_attr_id)])
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.buff_everything, cat_id=consts.EveEffCat.active)
    eve_fw_effect_id = client.mk_eve_item(
        attrs={eve_buff_type_attr_id: eve_buff_id, eve_buff_val_attr_id: -50},
        eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    eve_fighter_id = client.mk_eve_fighter(
        attrs={eve_agility_attr_id: 700, eve_mass_attr_id: 1000, eve_max_count_attr_id: 9})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_fighter_stats.align_time.one() == (approx(0.9704061), 1)
    # Action
    api_fw_effect = api_fit.add_fw_effect(type_id=eve_fw_effect_id)
    # Verification
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_fighter_stats.align_time.one() == (approx(0.485203), 1)
    # Action
    api_fw_effect.remove()
    # Verification
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_fighter_stats.align_time.one() == (approx(0.9704061), 1)


def test_incorrect_item_kind(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_module_id = client.mk_eve_item(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(align_time=True))
    assert api_module_stats.align_time is None


def test_not_requested(client, consts):
    eve_agility_attr_id = client.mk_eve_attr(id_=consts.EveAttr.agility)
    eve_mass_attr_id = client.mk_eve_attr(id_=consts.EveAttr.mass)
    eve_ship_id = client.mk_eve_ship(attrs={eve_agility_attr_id: 3.2, eve_mass_attr_id: 1050000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(align_time=False))
    with check_no_field():
        api_fit_stats.align_time  # ruff:ignore[useless-expression]
    api_ship_stats = api_ship.get_stats(options=ItemStatsOptions(align_time=False))
    with check_no_field():
        api_ship_stats.align_time  # ruff:ignore[useless-expression]
