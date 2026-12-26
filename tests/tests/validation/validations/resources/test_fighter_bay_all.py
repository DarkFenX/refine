from fw import approx, check_no_field
from fw.api import FitStatsOptions, ItemStatsOptions, ValOptions


def test_fail_single(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_fail_multiple_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 800, eve_count_attr_id: 12})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 15000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18600), approx(18600), approx(15000))
    api_fighter1_stats = api_fighter1.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter1_stats.fighter_bay_use.one() == approx(9000)
    api_fighter2_stats = api_fighter2.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter2_stats.fighter_bay_use.one() == approx(9600)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(18600)
    assert api_val.details.fighter_bay_all.max == approx(15000)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(9000), api_fighter2.id: approx(9600)}


def test_fail_multiple_struct(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 800, eve_count_attr_id: 12})
    eve_struct_id = client.mk_eve_struct(attrs={eve_max_attr_id: 15000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_struct_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18600), approx(18600), approx(15000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(18600)
    assert api_val.details.fighter_bay_all.max == approx(15000)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(9000), api_fighter2.id: approx(9600)}


def test_equal(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 9000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(9000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_known_failures(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 800, eve_count_attr_id: 12})
    eve_fighter3_id = client.mk_eve_item(attrs={eve_use_attr_id: -100, eve_count_attr_id: 5})
    eve_fighter4_id = client.mk_eve_item(attrs={eve_use_attr_id: 0, eve_count_attr_id: 20})
    eve_fighter5_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.5, eve_count_attr_id: 3})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    eve_other_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_other = api_fit.add_implant(type_id=eve_other_id)
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18600), approx(18600), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id]))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(18600)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter2.id: approx(9600)}
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter2.id]))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(18600)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(9000)}
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id, api_fighter2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id, api_other.id, api_fighter2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter3 = api_fit.add_fighter(type_id=eve_fighter3_id)
    # Verification - negative volume is considered as 0
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18600), approx(18600), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id, api_fighter2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter3.remove()
    api_fighter4 = api_fit.add_fighter(type_id=eve_fighter4_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18600), approx(18600), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id, api_fighter2.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter4.remove()
    api_fighter5 = api_fit.add_fighter(type_id=eve_fighter5_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(18601.5), approx(18601.5), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=[api_fighter1.id, api_fighter2.id]))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(18601.5)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter5.id: approx(1.5)}


def test_changed_count(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 5000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, count_override=6)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(6000), approx(6000), approx(5000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(6000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(6000)
    assert api_val.details.fighter_bay_all.max == approx(5000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(6000)}
    # Action
    api_fighter.change_fighter(count_override=5)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(5000), approx(5000), approx(5000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(5000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter.change_fighter(count_override=20)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(20000), approx(20000), approx(5000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(20000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(20000)
    assert api_val.details.fighter_bay_all.max == approx(5000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(20000)}
    # Action
    api_fighter.change_fighter(count_override=2)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(2000), approx(2000), approx(5000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(2000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter.change_fighter(count_override=None)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(5000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(5000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_modified_count(client, consts):
    # Max fighter squad size is never modified, so the lib just uses unmodified attributes for
    # faster access to the attr value
    eve_srq_id = client.mk_eve_item()
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.own_srq,
        loc=consts.EveModLoc.char,
        srq=eve_srq_id,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_count_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: 12}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    assert api_fighter.update().attrs[eve_count_attr_id].modified == approx(12)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_implant.remove()
    # Verification
    assert api_fighter.update().attrs[eve_count_attr_id].modified == approx(9)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_modified_use(client, consts):
    # Fighter volume is never modified, so the lib just uses unmodified attributes for faster access
    # to the attr value
    eve_srq_id = client.mk_eve_item()
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.own_srq,
        loc=consts.EveModLoc.char,
        srq=eve_srq_id,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_use_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9}, srqs={eve_srq_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: -50}, eff_ids=[eve_effect_id])
    eve_skill_id = client.mk_eve_skill(attrs={eve_mod_attr_id: -50}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=1)
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    assert api_fighter.update().attrs[eve_use_attr_id].modified == approx(250)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_implant.remove()
    # Verification
    assert api_fighter.update().attrs[eve_use_attr_id].modified == approx(500)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_skill.remove()
    # Verification
    assert api_fighter.update().attrs[eve_use_attr_id].modified == approx(1000)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_modified_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_max_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: 50}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    assert api_ship.update().attrs[eve_max_attr_id].modified == approx(8000)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_fit.add_implant(type_id=eve_implant_id)
    # Verification
    assert api_ship.update().attrs[eve_max_attr_id].modified == approx(12000)
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(12000))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_rounding(client, consts):
    # Volume/capacity shouldn't have its sum or individual values rounded
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.0002, eve_count_attr_id: 10})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.5227, eve_count_attr_id: 10})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 5.223})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(5.229), approx(5.229), approx(5.223))
    api_fighter1_stats = api_fighter1.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter1_stats.fighter_bay_use.one() == approx(0.002)
    api_fighter2_stats = api_fighter2.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter2_stats.fighter_bay_use.one() == approx(5.227)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(5.229)
    assert api_val.details.fighter_bay_all.max == approx(5.223)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(0.002), api_fighter2.id: approx(5.227)}


def test_float_tolerance(client, consts):
    # Modified max value carries a float error, use equal to its exact value should still fit
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_mod_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_mod_attr_id,
        affectee_attr_id=eve_max_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 23, eve_count_attr_id: 5})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 0.001, eve_count_attr_id: 1})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 100})
    eve_implant_id = client.mk_eve_item(attrs={eve_mod_attr_id: 15}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_implant(type_id=eve_implant_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    # Verification - 100 * 1.15 is slightly below 115 in floats
    assert api_ship.update().attrs[eve_max_attr_id].modified < 115
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification - the tolerance does not hide real excess
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(115.001)
    assert api_val.details.fighter_bay_all.max == approx(115)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(115), api_fighter2.id: approx(0.001)}


def test_no_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), None)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max is None
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_not_loaded_ship(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), None)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max is None
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_not_loaded_user(client, consts):
    # Just check that nothing crashes, not loaded items are not supposed to even be registered
    client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    eve_fighter_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(0), approx(0), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use is None
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_non_positive(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 0, eve_count_attr_id: 10})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 15, eve_count_attr_id: 10})
    eve_fighter3_id = client.mk_eve_item(attrs={eve_use_attr_id: -1, eve_count_attr_id: 10})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 125})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    api_fighter3 = api_fit.add_fighter(type_id=eve_fighter3_id)
    # Verification - items with negative volume are considered as 0, 0 volume users are not exposed
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(150), approx(150), approx(125))
    api_fighter1_stats = api_fighter1.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter1_stats.fighter_bay_use.one() == approx(0)
    api_fighter2_stats = api_fighter2.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter2_stats.fighter_bay_use.one() == approx(150)
    api_fighter3_stats = api_fighter3.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter3_stats.fighter_bay_use.one() == approx(0)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(150)
    assert api_val.details.fighter_bay_all.max == approx(125)
    assert api_val.details.fighter_bay_all.users == {api_fighter2.id: approx(150)}


def test_no_value_use(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter1_stats = api_fighter1.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter1_stats.fighter_bay_use.one() == approx(9000)
    api_fighter2_stats = api_fighter2.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter2_stats.fighter_bay_use.one() == approx(0)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(9000)}


def test_no_value_count(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter1_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_fighter2_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id)
    api_fighter2 = api_fit.add_fighter(type_id=eve_fighter2_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(10000), approx(10000), approx(8000))
    api_fighter1_stats = api_fighter1.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter1_stats.fighter_bay_use.one() == approx(9000)
    api_fighter2_stats = api_fighter2.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter2_stats.fighter_bay_use.one() == approx(1000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(10000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter1.id: approx(9000), api_fighter2.id: approx(1000)}


def test_no_value_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(0))
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(0)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_no_attr_use(client, consts):
    eve_use_attr_id = consts.EveAttr.volume
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification - users are assumed to take no resource when attribute does not exist
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(0)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_no_attr_max(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = consts.EveAttr.ftr_capacity
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 5})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification - when output attr does not exist, it is assumed to be 0
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(5000)
    assert api_val.details.fighter_bay_all.max == approx(0)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(5000)}


def test_no_attr_count(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = consts.EveAttr.ftr_sq_max_size
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 500})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification - users are assumed to take no resource when attribute does not exist
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(1000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(1000)
    assert api_val.details.fighter_bay_all.max == approx(500)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(1000)}


def test_criterion_fighter_state(client, consts):
    # Fighters take fighter bay volume in any state
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id, state=consts.ApiMinionState.in_bay)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(9000), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.in_space)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(0), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}
    # Action
    api_fighter.change_fighter(state=consts.ApiMinionState.engaging)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(0), approx(9000), approx(8000))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(9000)
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is False
    assert api_val.details.fighter_bay_all.used == approx(9000)
    assert api_val.details.fighter_bay_all.max == approx(8000)
    assert api_val.details.fighter_bay_all.users == {api_fighter.id: approx(9000)}


def test_criterion_item_kind(client, consts):
    # Validation and item stat apply only to fighters
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_item_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 900, eve_use_attr_id: 1000})
    eve_autocharge_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_abil_launch_bomb_type)
    eve_autocharge_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.ftr_abil_launch_bomb,
        cat_id=consts.EveEffCat.active)
    eve_fighter_id = client.mk_eve_item(attrs={eve_autocharge_attr_id: eve_item_id}, eff_ids=[eve_autocharge_effect_id])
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
        type_id=eve_item_id,
        state=consts.ApiModuleState.overload,
        charge_type_id=eve_item_id)
    api_rig = api_fit.add_rig(type_id=eve_item_id)
    api_service = api_fit.add_service(type_id=eve_item_id, state=consts.ApiServiceState.online)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_item_id, level=5)
    api_stance = api_fit.set_stance(type_id=eve_item_id)
    api_subsystem = api_fit.add_subsystem(type_id=eve_item_id)
    # Verification
    assert len(api_fighter.autocharges) == 1
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=True))
    assert api_fit_stats.fighter_bay.one() == (approx(0), approx(0), approx(900))
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
    assert api_fighter_stats.fighter_bay_use.one() == approx(0)
    api_others = [
        api_booster, api_character, api_drone, api_fighter.autocharges[eve_autocharge_effect_id], api_fw_effect,
        api_implant, api_module, api_module.charge, api_rig, api_service, api_ship, api_skill, api_stance,
        api_subsystem]
    for api_other in api_others:
        api_other_stats = api_other.get_stats(options=ItemStatsOptions(fighter_bay_use=True))
        assert api_other_stats.fighter_bay_use is None
    api_val = api_fit.validate(options=ValOptions(fighter_bay_all=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_stat_not_requested(client, consts):
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_max_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_capacity)
    eve_count_attr_id = client.mk_eve_attr(id_=consts.EveAttr.ftr_sq_max_size)
    eve_fighter_id = client.mk_eve_item(attrs={eve_use_attr_id: 1000, eve_count_attr_id: 9})
    eve_ship_id = client.mk_eve_ship(attrs={eve_max_attr_id: 8000})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fighter = api_fit.add_fighter(type_id=eve_fighter_id)
    # Verification
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(fighter_bay=False))
    with check_no_field():
        api_fit_stats.fighter_bay  # ruff:ignore[useless-expression]
    api_fighter_stats = api_fighter.get_stats(options=ItemStatsOptions(fighter_bay_use=False))
    with check_no_field():
        api_fighter_stats.fighter_bay_use  # ruff:ignore[useless-expression]
