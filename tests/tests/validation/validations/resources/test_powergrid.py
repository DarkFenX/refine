from fw import Muta, approx, check_no_field
from fw.api import FitStatsOptions, ItemStatsOptions, StatsOptionRounding, ValOptions


def test_fail_single(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 150
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 150}


def test_fail_multiple_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 50})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 100})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 125)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module1.id: 50, api_module2.id: 100}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module1.id: 50, api_module2.id: 100}


def test_fail_multiple_struct(client, consts):
    # Test service PG use as well
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 50})
    eve_service_id = client.mk_eve_item(attrs={eve_use_attr_id: 100})
    eve_struct_id = client.mk_eve_struct(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_struct_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_service = api_fit.add_service(type_id=eve_service_id, state=consts.ApiServiceState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 50
    api_service_stats = api_service.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_service_stats.powergrid_use.one() == 100
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 50, api_service.id: 100}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 50, api_service.id: 100}


def test_equal(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 150})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 150)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def setup_half_test(*, client, consts):
    # The effect multiplies use and output of the item it is on by 1.1 and by 1.15. Order of
    # modifiers with the same operator is random in EVE, and halves can go both ways because of it:
    # 5 turns into 6.32 or 6.33, 15 turns into 18.97 or 18.98
    eve_mult_attr1_id = client.mk_eve_attr(def_val=1.1)
    eve_mult_attr2_id = client.mk_eve_attr(def_val=1.15)
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_use_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_mult_attr1_id,
        affectee_attr_id=eve_use_attr_id)
    eve_use_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_mult_attr2_id,
        affectee_attr_id=eve_use_attr_id)
    eve_max_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_mult_attr1_id,
        affectee_attr_id=eve_max_attr_id)
    eve_max_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_mult_attr2_id,
        affectee_attr_id=eve_max_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod1, eve_use_mod2, eve_max_mod1, eve_max_mod2])
    return eve_use_attr_id, eve_max_attr_id, eve_effect_id


def test_known_failures(client, consts):
    eve_use_attr_id, eve_max_attr_id, eve_effect_id = setup_half_test(client=client, consts=consts)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 100})
    eve_module3_id = client.mk_eve_item(attrs={eve_use_attr_id: -10})
    eve_module4_id = client.mk_eve_item(attrs={eve_use_attr_id: 0})
    eve_module5_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.5})
    eve_module6_id = client.mk_eve_item(attrs={eve_use_attr_id: 5}, eff_ids=[eve_effect_id])
    eve_ship1_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    eve_ship2_id = client.mk_eve_ship(attrs={eve_max_attr_id: 12.64})
    eve_other_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_other = api_fit.add_implant(type_id=eve_other_id)
    api_fit.set_ship(type_id=eve_ship1_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 125)
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id],
        powergrid_pessimistic=[api_module1.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (250, 125)
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id],
        powergrid_pessimistic=[api_module1.id]))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 250
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module2.id: 100}
    assert api_val.details.powergrid_pessimistic.used == 250
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module2.id: 100}
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module2.id],
        powergrid_pessimistic=[api_module2.id]))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 250
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module1.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 250
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module1.id: 150}
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_other.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_other.id, api_module2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module3 = api_fit.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (240, 125)
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module3.remove()
    api_module4 = api_fit.add_module(type_id=eve_module4_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (250, 125)
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module4.remove()
    api_module5 = api_fit.add_module(type_id=eve_module5_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (250.5, 125)
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id]))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 250.5
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module5.id: 0.5}
    assert api_val.details.powergrid_pessimistic.used == 250.5
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module5.id: 0.5}
    # Known failures of one validation do not affect the other one
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id, api_module5.id],
        powergrid_pessimistic=[api_module1.id]))
    assert api_val.passed is False
    with check_no_field():
        api_val.details.powergrid_optimistic  # ruff:ignore[useless-expression]
    assert api_val.details.powergrid_pessimistic == (250.5, 125, {api_module2.id: 100, api_module5.id: 0.5})
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id, api_module5.id]))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic == (250.5, 125, {api_module2.id: 100, api_module5.id: 0.5})
    with check_no_field():
        api_val.details.powergrid_pessimistic  # ruff:ignore[useless-expression]
    # Action
    api_module5.remove()
    api_module1.change_module(type_id=eve_module6_id)
    api_module2.change_module(type_id=eve_module6_id)
    api_fit.set_ship(type_id=eve_ship2_id)
    # Verification - use is within the limit only if it is rounded down
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id],
        powergrid_pessimistic=[api_module1.id]))
    assert api_val.passed is False
    with check_no_field():
        api_val.details.powergrid_optimistic  # ruff:ignore[useless-expression]
    assert api_val.details.powergrid_pessimistic == (12.66, 12.64, {api_module2.id: 6.33})
    api_val = api_fit.validate(options=ValOptions(
        powergrid_optimistic=[api_module1.id, api_module2.id],
        powergrid_pessimistic=[api_module1.id, api_module2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_modified_use(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_srq_id = client.mk_eve_item()
    eve_implant_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_implant_effect_id = client.mk_eve_effect(mod_info=[eve_implant_mod])
    eve_level_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_mod_attr_id)
    eve_level_effect_id = client.mk_eve_effect(mod_info=[eve_level_mod])
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: -50}, eff_ids=[eve_implant_effect_id])
    eve_skill_id = client.mk_eve_skill(attrs={eve_mod_attr_id: -10}, eff_ids=[eve_level_effect_id, eve_skill_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 250}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(250)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (approx(250), approx(100))
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == approx(250)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(250)
    assert api_val.details.powergrid_optimistic.max == approx(100)
    assert api_val.details.powergrid_optimistic.users == {api_module.id: approx(250)}
    assert api_val.details.powergrid_pessimistic.used == approx(250)
    assert api_val.details.powergrid_pessimistic.max == approx(100)
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: approx(250)}
    # Action
    api_fit.add_implant(type_id=eve_implant_id)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(125)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (approx(125), approx(100))
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == approx(125)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(125)
    assert api_val.details.powergrid_optimistic.max == approx(100)
    assert api_val.details.powergrid_optimistic.users == {api_module.id: approx(125)}
    assert api_val.details.powergrid_pessimistic.used == approx(125)
    assert api_val.details.powergrid_pessimistic.max == approx(100)
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: approx(125)}
    # Action
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(112.5)
    assert api_val.details.powergrid_pessimistic.used == approx(112.5)
    # Action
    api_skill.change_skill(level=3)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == approx(87.5)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (approx(87.5), approx(100))
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == approx(87.5)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_skill.change_skill(state=False)
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(125)
    assert api_val.details.powergrid_pessimistic.used == approx(125)
    # Action
    api_skill.change_skill(state=True, effect_modes={eve_skill_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(125)
    assert api_val.details.powergrid_pessimistic.used == approx(125)
    # Action
    api_skill.change_skill(effect_modes={eve_skill_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_skill.remove()
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == approx(125)
    assert api_val.details.powergrid_pessimistic.used == approx(125)


def test_modified_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_max_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 120})
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: 50}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    assert api_ship.update().attrs[eve_max_attr_id].modified == 120
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 120)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 120
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 120
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 150}
    # Action
    api_fit.add_implant(type_id=eve_implant_id)
    # Verification
    assert api_ship.update().attrs[eve_max_attr_id].modified == 180
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 180)
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_mutation_use(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_base_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 120})
    eve_mutated_module_id = client.mk_eve_item(is_dynamic=True)
    eve_mutator_id = client.mk_eve_mutator(
        items=[([eve_base_module_id], eve_mutated_module_id)],
        attrs={eve_use_attr_id: (0.8, 1.2)})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_base_module_id, state=consts.ApiModuleState.online)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == 120
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (120, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 120
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(mutation=(eve_mutator_id, {eve_use_attr_id: Muta.roll_to_api(val=0.7)}))
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == 129.6
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (129.6, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 129.6
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 129.6
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 129.6}
    assert api_val.details.powergrid_pessimistic.used == 129.6
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 129.6}
    # Action
    api_module.change_module(mutation={eve_use_attr_id: Muta.roll_to_api(val=0.8)})
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == 134.4
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (134.4, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 134.4
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 134.4
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 134.4}
    assert api_val.details.powergrid_pessimistic.used == 134.4
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 134.4}
    # Action
    api_module.change_module(mutation=None)
    # Verification
    assert api_module.update().attrs[eve_use_attr_id].modified == 120
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (120, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 120
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_rounding(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.006})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 5.227})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 5.234})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(5.24, 5.23), (5.24, 5.23)]
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module1_stats.powergrid_use == [0.01, 0.01]
    api_module2_stats = api_module2.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module2_stats.powergrid_use == [5.23, 5.23]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 5.24
    assert api_val.details.powergrid_optimistic.max == 5.23
    assert api_val.details.powergrid_optimistic.users == {api_module1.id: 0.01, api_module2.id: 5.23}
    assert api_val.details.powergrid_pessimistic.used == 5.24
    assert api_val.details.powergrid_pessimistic.max == 5.23
    assert api_val.details.powergrid_pessimistic.users == {api_module1.id: 0.01, api_module2.id: 5.23}


def test_rounding_half(client, consts):
    # When EVE can round a half both ways, it is rounded in favor of the fit in the optimistic
    # validation, so that it is not invalid when EVE can allow it, and against the fit in the
    # pessimistic one. Stats have the same choice, and are optimistic by default
    eve_use_attr_id, eve_max_attr_id, eve_effect_id = setup_half_test(client=client, consts=consts)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 5}, eff_ids=[eve_effect_id])
    eve_ship1_id = client.mk_eve_ship(attrs={eve_max_attr_id: 15}, eff_ids=[eve_effect_id])
    eve_ship2_id = client.mk_eve_ship(attrs={eve_max_attr_id: 18.95})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    api_module1 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_module3 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(),
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(18.96, 18.98), (18.96, 18.98), (18.99, 18.97)]
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (18.96, 18.98)
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module1_stats.powergrid_use == [6.32, 6.32, 6.33]
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module1_stats.powergrid_use.one() == 6.32
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    with check_no_field():
        api_val.details.powergrid_optimistic  # ruff:ignore[useless-expression]
    assert api_val.details.powergrid_pessimistic.used == 18.99
    assert api_val.details.powergrid_pessimistic.max == 18.97
    assert api_val.details.powergrid_pessimistic.users == {
        api_module1.id: 6.33,
        api_module2.id: 6.33,
        api_module3.id: 6.33}
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(18.96, 18.95), (18.96, 18.95), (18.99, 18.95)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 18.96
    assert api_val.details.powergrid_optimistic.max == 18.95
    assert api_val.details.powergrid_optimistic.users == {
        api_module1.id: 6.32,
        api_module2.id: 6.32,
        api_module3.id: 6.32}
    assert api_val.details.powergrid_pessimistic.used == 18.99
    assert api_val.details.powergrid_pessimistic.max == 18.95
    assert api_val.details.powergrid_pessimistic.users == {
        api_module1.id: 6.33,
        api_module2.id: 6.33,
        api_module3.id: 6.33}


def test_rounding_half_limit(client, consts):
    # Only one of items is on a half, so difference between validations is 0.01
    eve_use_attr_id, eve_max_attr_id, eve_effect_id = setup_half_test(client=client, consts=consts)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 5}, eff_ids=[eve_effect_id])
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 12.65})
    eve_module3_id = client.mk_eve_item(attrs={eve_use_attr_id: 6.32})
    eve_ship1_id = client.mk_eve_ship(attrs={eve_max_attr_id: 18.98})
    eve_ship2_id = client.mk_eve_ship(attrs={eve_max_attr_id: 18.97})
    eve_ship3_id = client.mk_eve_ship(attrs={eve_max_attr_id: 15}, eff_ids=[eve_effect_id])
    eve_ship4_id = client.mk_eve_ship(attrs={eve_max_attr_id: 18.96})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship1_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    # Verification - 18.98 out of 18.98
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fit.set_ship(type_id=eve_ship2_id)
    # Verification - 18.98 out of 18.97
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    with check_no_field():
        api_val.details.powergrid_optimistic  # ruff:ignore[useless-expression]
    assert api_val.details.powergrid_pessimistic.used == 18.98
    assert api_val.details.powergrid_pessimistic.max == 18.97
    assert api_val.details.powergrid_pessimistic.users == {api_module1.id: 6.33, api_module2.id: 12.65}
    # Action
    api_module1.change_module(type_id=eve_module3_id)
    # Verification - nothing is on a half
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    # Action
    api_module1.change_module(type_id=eve_module1_id)
    api_fit.set_ship(type_id=eve_ship3_id)
    # Verification - output is rounded against the fit as well
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    with check_no_field():
        api_val.details.powergrid_optimistic  # ruff:ignore[useless-expression]
    assert api_val.details.powergrid_pessimistic == (18.98, 18.97, {api_module1.id: 6.33, api_module2.id: 12.65})
    # Action
    api_fit.set_ship(type_id=eve_ship4_id)
    # Verification - over the limit regardless of rounding
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic == (18.97, 18.96, {api_module1.id: 6.32, api_module2.id: 12.65})
    assert api_val.details.powergrid_pessimistic == (18.98, 18.96, {api_module1.id: 6.33, api_module2.id: 12.65})


def test_rounding_half_modified(client, consts):
    # When a half goes one way regardless of order of modifiers, EVE always rounds it this way, and
    # both validations and stats do the same
    eve_use_affector_attr_id = client.mk_eve_attr()
    eve_max_affector_attr_id = client.mk_eve_attr()
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_use_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_use_affector_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_max_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_max_affector_attr_id,
        affectee_attr_id=eve_max_attr_id)
    eve_use_effect_id = client.mk_eve_effect(mod_info=[eve_use_mod])
    eve_max_effect_id = client.mk_eve_effect(mod_info=[eve_max_mod])
    eve_implant1_id = client.mk_eve_item(attrs={eve_use_affector_attr_id: -10}, eff_ids=[eve_use_effect_id])
    eve_rig_id = client.mk_eve_item(attrs={eve_use_affector_attr_id: 5}, eff_ids=[eve_use_effect_id])
    eve_implant2_id = client.mk_eve_item(attrs={eve_max_affector_attr_id: 5}, eff_ids=[eve_max_effect_id])
    # Thrasher from pyfa issue 1962: it has 7 modules with use of 10.395, which goes down, so EVE
    # shows the fit as valid
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 11})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 14.75 / 0.945})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 87.5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_implant(type_id=eve_implant1_id)
    api_fit.add_rig(type_id=eve_rig_id)
    api_modules = [
        api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
        for _ in range(7)]
    api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(87.48, 87.5), (87.48, 87.5)]
    api_module_stats = api_modules[0].get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module_stats.powergrid_use == [10.39, 10.39]
    assert api_modules[0].update().attrs[eve_use_attr_id].modified == 10.39
    # Action
    api_fit.add_implant(type_id=eve_implant2_id)
    # Verification - modified output is on a half as well, and goes up
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(87.48, 91.88), (87.48, 91.88)]
    assert api_ship.update().attrs[eve_max_attr_id].modified == 91.88
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True


def test_rounding_half_no_max(client, consts):
    # Use which is seen only when it is rounded up, and no resource at all. It is 0.1 - 0.4 + 0.305,
    # and it can go both ways because of the random order of additions
    eve_add_attr1_id = client.mk_eve_attr(def_val=-0.4)
    eve_add_attr2_id = client.mk_eve_attr(def_val=0.305)
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_add_attr1_id,
        affectee_attr_id=eve_use_attr_id)
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_add_attr2_id,
        affectee_attr_id=eve_use_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod1, eve_mod2])
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.1}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, None), (0.01, None)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_pessimistic == (0.01, None, {api_module.id: 0.01})
    # Action
    api_fit.set_ship(type_id=eve_ship_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 0), (0.01, 0)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_pessimistic == (0.01, 0, {api_module.id: 0.01})
    # Action
    api_module.change_module(state=consts.ApiModuleState.offline)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 0), (0, 0)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_sum_rounding(client, consts):
    # Individual PG attribute values are rounded to 2nd decimal digit; check that total sum of users
    # is rounded; if there would be no rounding, one of sums of 0.1 elements would lead to float
    # inaccuracies
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 0.15})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    for i in range(1, 21):
        # Action
        api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
        if i == 1:
            continue
        # Verification
        api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
        assert api_fit_stats.powergrid == [(round(i / 10, 1), 0.15), (round(i / 10, 1), 0.15)]
        api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
        assert api_val.passed is False
        assert api_val.details.powergrid_optimistic.used == round(i / 10, 1)
        assert api_val.details.powergrid_optimistic.max == 0.15
        assert len(api_val.details.powergrid_optimistic.users) == i
        assert api_val.details.powergrid_pessimistic.used == round(i / 10, 1)
        assert api_val.details.powergrid_pessimistic.max == 0.15
        assert len(api_val.details.powergrid_pessimistic.users) == i


def test_float_tolerance(client, consts):
    # Float errors make sums of use slightly higher than they should be; big numbers have bigger
    # errors
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1600000.1})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.01})
    eve_module3_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.1})
    eve_module4_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.2})
    eve_module5_id = client.mk_eve_item(attrs={eve_use_attr_id: -0.3})
    eve_ship1_id = client.mk_eve_ship(attrs={eve_max_attr_id: 4800000.3})
    eve_ship2_id = client.mk_eve_ship(attrs={eve_max_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit1.set_ship(type_id=eve_ship1_id)
    api_modules = [
        api_fit1.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
        for _ in range(3)]
    api_fit2 = api_sol.create_fit()
    api_fit2.set_ship(type_id=eve_ship2_id)
    for eve_module_id in (eve_module3_id, eve_module4_id, eve_module5_id):
        api_fit2.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit1_stats = api_fit1.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit1_stats.powergrid.one() == (4800000.3, 4800000.3)
    api_val = api_fit1.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Verification - it works around 0 as well
    api_fit2_stats = api_fit2.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit2_stats.powergrid.one() == (0, 0)
    api_val = api_fit2.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module = api_fit1.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    # Verification - the tolerance does not hide real excess
    api_val = api_fit1.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    users = {api_module.id: 0.01, **dict.fromkeys((v.id for v in api_modules), 1600000.1)}
    assert api_val.details.powergrid_optimistic == (4800000.31, 4800000.3, users)
    assert api_val.details.powergrid_pessimistic == (4800000.31, 4800000.3, users)


def test_no_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 5})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(5, None), (5, None)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 5
    assert api_val.details.powergrid_optimistic.max is None
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 5}
    assert api_val.details.powergrid_pessimistic.used == 5
    assert api_val.details.powergrid_pessimistic.max is None
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 5}


def test_not_loaded_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 5})
    eve_ship_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(5, None), (5, None)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 5
    assert api_val.details.powergrid_optimistic.max is None
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 5}
    assert api_val.details.powergrid_pessimistic.used == 5
    assert api_val.details.powergrid_pessimistic.max is None
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 5}


def test_not_loaded_user(client, consts):
    # Just check that nothing crashes, not loaded items are not supposed to even be registered
    client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    eve_module_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 125), (0, 125)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module_stats.powergrid_use is None
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_not_loaded_user_service(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_struct_id = client.mk_eve_struct(attrs={eve_max_attr_id: 125})
    eve_service_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_struct_id)
    api_service = api_fit.add_service(type_id=eve_service_id, state=consts.ApiServiceState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 125), (0, 125)]
    api_service_stats = api_service.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_service_stats.powergrid_use is None
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_non_positive(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 0})
    eve_module2_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_module3_id = client.mk_eve_item(attrs={eve_use_attr_id: -10})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_module3 = api_fit.add_module(type_id=eve_module3_id, state=consts.ApiModuleState.online)
    # Verification - items with negative and 0 use are not exposed
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (140, 125)
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module1_stats.powergrid_use.one() == 0
    api_module2_stats = api_module2.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module2_stats.powergrid_use.one() == 150
    api_module3_stats = api_module3.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module3_stats.powergrid_use.one() == -10
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 140
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module2.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 140
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module2.id: 150}


def test_no_value_use(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module1_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_module2_id = client.mk_eve_item()
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module1 = api_fit.add_module(type_id=eve_module1_id, state=consts.ApiModuleState.online)
    api_module2 = api_fit.add_module(type_id=eve_module2_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(150, 125), (150, 125)]
    api_module1_stats = api_module1.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module1_stats.powergrid_use == [150, 150]
    api_module2_stats = api_module2.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module2_stats.powergrid_use == [0, 0]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module1.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module1.id: 150}


def test_no_value_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(150, 0), (150, 0)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 0
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 0
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 150}


def test_no_attr_use(client, consts):
    eve_use_attr_id = consts.EveAttr.power
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification - users are assumed to take no resource when attribute does not exist
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 0), (0, 0)]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_module_stats.powergrid_use == [0, 0]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_no_attr_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = consts.EveAttr.power_output
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 50})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification - when output attr does not exist, it is assumed to be 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(50, 0), (50, 0)]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 50
    assert api_val.details.powergrid_optimistic.max == 0
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 50}
    assert api_val.details.powergrid_pessimistic.used == 50
    assert api_val.details.powergrid_pessimistic.max == 0
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 50}


def test_criterion_module_state(client, consts):
    # Item stat is the same in every state, fit stat and validation count only online modules
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.offline)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (0, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 150
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (150, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 150
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_module.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_module.id: 150}
    # Action
    api_module.change_module(state=consts.ApiModuleState.offline)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (0, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 150
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_criterion_service_state(client, consts):
    # Item stat is the same in every state, fit stat and validation count only online services
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_service_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_struct_id = client.mk_eve_struct(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_struct_id)
    api_service = api_fit.add_service(type_id=eve_service_id, state=consts.ApiServiceState.offline)
    api_options = [
        StatsOptionRounding(rounding=consts.ApiStatRounding.optimistic),
        StatsOptionRounding(rounding=consts.ApiStatRounding.pessimistic)]
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 125), (0, 125)]
    api_service_stats = api_service.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_service_stats.powergrid_use == [150, 150]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_service.change_service(state=consts.ApiServiceState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(150, 125), (150, 125)]
    api_service_stats = api_service.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_service_stats.powergrid_use == [150, 150]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is False
    assert api_val.details.powergrid_optimistic.used == 150
    assert api_val.details.powergrid_optimistic.max == 125
    assert api_val.details.powergrid_optimistic.users == {api_service.id: 150}
    assert api_val.details.powergrid_pessimistic.used == 150
    assert api_val.details.powergrid_pessimistic.max == 125
    assert api_val.details.powergrid_pessimistic.users == {api_service.id: 150}
    # Action
    api_service.change_service(state=consts.ApiServiceState.offline)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=api_options))
    assert api_fit_stats.powergrid == [(0, 125), (0, 125)]
    api_service_stats = api_service.get_stats(options=ItemStatsOptions(powergrid_use=api_options))
    assert api_service_stats.powergrid_use == [150, 150]
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_criterion_item_kind(client, consts):
    # Validation and item stat apply only to modules
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_item_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_module_id = client.mk_eve_item()
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125, eve_use_attr_id: 150})
    eve_autocharge_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_abil_launch_bomb_type)
    eve_autocharge_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.ftr_abil_launch_bomb,
        cat_id=consts.EveEffCat.active)
    eve_fighter_id = client.mk_eve_item(
        attrs={eve_autocharge_attr_id: eve_item_id, eve_use_attr_id: 150},
        eff_ids=[eve_autocharge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_booster = api_fit.add_booster(type_id=eve_item_id)
    api_character = api_fit.set_character(type_id=eve_item_id)
    api_drone = api_fit.add_drone(type_id=eve_item_id, state=consts.ApiMinionState.engaging)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.engaging)
    api_fw_effect = api_fit.add_fw_effect(type_id=eve_item_id)
    api_implant = api_fit.add_implant(type_id=eve_item_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.overload,
        charge_type_id=eve_item_id)
    api_rig = api_fit.add_rig(type_id=eve_item_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_item_id, level=5)
    api_stance = api_fit.set_stance(type_id=eve_item_id)
    api_subsystem = api_fit.add_subsystem(type_id=eve_item_id)
    # Verification
    assert len(api_fighter.autocharges) == 1
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=True))
    assert api_fit_stats.powergrid.one() == (0, 125)
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=True))
    assert api_module_stats.powergrid_use.one() == 0
    api_others = [
        api_booster, api_character, api_drone, api_fighter, api_fighter.autocharges[eve_autocharge_effect_id],
        api_fw_effect, api_implant, api_module.charge, api_rig, api_ship, api_skill, api_stance, api_subsystem]
    for api_other in api_others:
        api_other_stats = api_other.get_stats(options=ItemStatsOptions(powergrid_use=True))
        assert api_other_stats.powergrid_use is None
    api_val = api_fit.validate(options=ValOptions(powergrid_optimistic=True, powergrid_pessimistic=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_stat_not_requested(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_module_id = client.mk_eve_item(attrs={eve_use_attr_id: 150})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(powergrid=False))
    with check_no_field():
        api_fit_stats.powergrid  # ruff:ignore[useless-expression]
    api_module_stats = api_module.get_stats(options=ItemStatsOptions(powergrid_use=False))
    with check_no_field():
        api_module_stats.powergrid_use  # ruff:ignore[useless-expression]
