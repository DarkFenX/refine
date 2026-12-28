from fw import check_no_field
from fw.api import ValOptions


def test_modified(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_mod_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_cycle_time_attr_id)
    eve_mod_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_module_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_implant1_id = client.mk_eve_implant(attrs={eve_mod_attr_id: -99}, eff_ids=[eve_mod_effect_id])
    eve_implant2_id = client.mk_eve_implant(attrs={eve_mod_attr_id: -100}, eff_ids=[eve_mod_effect_id])
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_implant = api_fit.add_implant(type_id=eve_implant1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_implant.change_implant(type_id=eve_implant2_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(state=consts.ApiModuleState.online)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module.id: [eve_effect_id]}
    # Action
    api_implant.remove()
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_no_valid_value(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id = client.mk_eve_module(eff_ids=[eve_effect1_id], defeff_id=eve_effect1_id)
    eve_module2_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: 0},
        eff_ids=[eve_effect1_id],
        defeff_id=eve_effect1_id)
    eve_module3_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: -10000},
        eff_ids=[eve_effect1_id],
        defeff_id=eve_effect1_id)
    eve_drone_id = client.mk_eve_drone(eff_ids=[eve_effect2_id], defeff_id=eve_effect2_id)
    eve_fighter_id = client.mk_eve_fighter(eff_ids=[eve_effect2_id], defeff_id=eve_effect2_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    api_module3 = api_fit.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.active)
    api_drone = api_fit.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.engaging)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {
        api_module1.id: [eve_effect1_id],
        api_module2.id: [eve_effect1_id],
        api_module3.id: [eve_effect1_id],
        api_drone.id: [eve_effect2_id],
        api_fighter.id: [eve_effect2_id]}


def test_effect_modes(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect1_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_effect2_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(eff_ids=[eve_effect1_id, eve_effect2_id], defeff_id=eve_effect1_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module.id: [eve_effect1_id]}
    # Action
    api_module.change_module(effect_modes={eve_effect2_id: consts.ApiEffMode.force_run})
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module.id: sorted([eve_effect1_id, eve_effect2_id])}
    # Action
    api_module.change_module(effect_modes={
        eve_effect1_id: consts.ApiEffMode.force_stop,
        eve_effect2_id: consts.ApiEffMode.force_stop})
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_known_failures(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_module2_id = client.mk_eve_module(eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.active)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    api_module3 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=[api_module2.id]))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module3.id: [eve_effect_id]}
    api_val = api_fit.validate(options=ValOptions(effect_duration=[api_module3.id]))
    assert api_val.passed is False
    assert api_val.details.effect_duration == {api_module2.id: [eve_effect_id]}
    api_val = api_fit.validate(options=ValOptions(effect_duration=[api_module1.id, api_module2.id, api_module3.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_no_duration_attr(client, consts):
    # Some effects are active, but do not specify duration, e.g. cloaks
    eve_effect_id = client.mk_eve_effect(id_=consts.EveEffect.cloaking, cat_id=consts.EveEffCat.active)
    eve_module_id = client.mk_eve_module(eff_ids=[eve_effect_id], defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_focused_script(client, consts):
    # Scripts which make warp disruption field generators focused have effect which specifies
    # duration, but no value for it. Charges cycle with their module, so it's not a problem
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_module_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.warp_disrupt_sphere,
        cat_id=consts.EveEffCat.active,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.ship_mod_focused_warp_disruption_script,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 30000},
        eff_ids=[eve_module_effect_id],
        defeff_id=eve_module_effect_id)
    eve_charge_id = client.mk_eve_charge(
        attrs={eve_volume_attr_id: 1},
        eff_ids=[eve_charge_effect_id],
        defeff_id=eve_charge_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(
        type_id=eve_module_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    # Verification
    assert api_module.charge.update().effects[eve_charge_effect_id].running is True
    api_val = api_fit.validate(options=ValOptions(effect_duration=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
