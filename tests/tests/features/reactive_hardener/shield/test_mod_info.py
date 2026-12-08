from fw import approx
from tests.features.reactive_hardener import make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_normal(client, consts):
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_implant_attr_id = client.mk_eve_attr()
    eve_implant_mods = [
        client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=consts.EveModLoc.ship,
            op=consts.EveModOp.post_percent,
            affector_attr_id=eve_implant_attr_id,
            affectee_attr_id=attr_id)
        for attr_id in (
            eve_basic_info.shield_res_em_attr_id,
            eve_basic_info.shield_res_therm_attr_id,
            eve_basic_info.shield_res_kin_attr_id,
            eve_basic_info.shield_res_expl_attr_id)]
    eve_implant_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=eve_implant_mods)
    eve_implant_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
        attrs={eve_implant_attr_id: -10},
        eff_ids=[eve_implant_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.675)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.735)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.735)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.915)
    api_rsh_mod_em = api_rsh.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_em_attr_id,
        affector_item_id=api_implant.id).one()
    assert api_rsh_mod_em.op == consts.ApiModOp.post_percent
    assert api_rsh_mod_em.initial_str == approx(-10)
    assert api_rsh_mod_em.stacking_mult is None
    assert api_rsh_mod_em.applied_str == approx(-10)
    assert api_rsh_mod_em.affectors.one().item_id == api_implant.id
    assert api_rsh_mod_em.affectors.one().attr_id == eve_implant_attr_id
    api_rsh_mod_therm = api_rsh.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_therm_attr_id,
        affector_item_id=api_implant.id).one()
    assert api_rsh_mod_therm.op == consts.ApiModOp.post_percent
    assert api_rsh_mod_therm.initial_str == approx(-10)
    assert api_rsh_mod_therm.stacking_mult is None
    assert api_rsh_mod_therm.applied_str == approx(-10)
    assert api_rsh_mod_therm.affectors.one().item_id == api_implant.id
    assert api_rsh_mod_therm.affectors.one().attr_id == eve_implant_attr_id
    api_rsh_mod_kin = api_rsh.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_kin_attr_id,
        affector_item_id=api_implant.id).one()
    assert api_rsh_mod_kin.op == consts.ApiModOp.post_percent
    assert api_rsh_mod_kin.initial_str == approx(-10)
    assert api_rsh_mod_kin.stacking_mult is None
    assert api_rsh_mod_kin.applied_str == approx(-10)
    assert api_rsh_mod_kin.affectors.one().item_id == api_implant.id
    assert api_rsh_mod_kin.affectors.one().attr_id == eve_implant_attr_id
    api_rsh_mod_expl = api_rsh.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_expl_attr_id,
        affector_item_id=api_implant.id).one()
    assert api_rsh_mod_expl.op == consts.ApiModOp.post_percent
    assert api_rsh_mod_expl.initial_str == approx(-10)
    assert api_rsh_mod_expl.stacking_mult is None
    assert api_rsh_mod_expl.applied_str == approx(-10)
    assert api_rsh_mod_expl.affectors.one().item_id == api_implant.id
    assert api_rsh_mod_expl.affectors.one().attr_id == eve_implant_attr_id
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.432)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.46305)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.441)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4575)
    api_ship_mod_em = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_em_attr_id,
        affector_item_id=api_rsh.id).one()
    assert api_ship_mod_em.op == consts.ApiModOp.pre_mul
    assert api_ship_mod_em.initial_str == approx(0.675)
    assert api_ship_mod_em.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_ship_mod_em.applied_str == approx(0.675)
    assert api_ship_mod_em.affectors.one().item_id == api_rsh.id
    assert api_ship_mod_em.affectors.one().attr_id == eve_basic_info.shield_res_em_attr_id
    api_ship_mod_therm = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_therm_attr_id,
        affector_item_id=api_rsh.id).one()
    assert api_ship_mod_therm.op == consts.ApiModOp.pre_mul
    assert api_ship_mod_therm.initial_str == approx(0.735)
    assert api_ship_mod_therm.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_ship_mod_therm.applied_str == approx(0.735)
    assert api_ship_mod_therm.affectors.one().item_id == api_rsh.id
    assert api_ship_mod_therm.affectors.one().attr_id == eve_basic_info.shield_res_therm_attr_id
    api_ship_mod_kin = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_kin_attr_id,
        affector_item_id=api_rsh.id).one()
    assert api_ship_mod_kin.op == consts.ApiModOp.pre_mul
    assert api_ship_mod_kin.initial_str == approx(0.735)
    assert api_ship_mod_kin.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_ship_mod_kin.applied_str == approx(0.735)
    assert api_ship_mod_kin.affectors.one().item_id == api_rsh.id
    assert api_ship_mod_kin.affectors.one().attr_id == eve_basic_info.shield_res_kin_attr_id
    api_ship_mod_expl = api_ship.mods.find_by_affector_item(
        affectee_attr_id=eve_basic_info.shield_res_expl_attr_id,
        affector_item_id=api_rsh.id).one()
    assert api_ship_mod_expl.op == consts.ApiModOp.pre_mul
    assert api_ship_mod_expl.initial_str == approx(0.915)
    assert api_ship_mod_expl.stacking_mult == approx(consts.PenaltyStr.p1)
    assert api_ship_mod_expl.applied_str == approx(0.915)
    assert api_ship_mod_expl.affectors.one().item_id == api_rsh.id
    assert api_ship_mod_expl.affectors.one().attr_id == eve_basic_info.shield_res_expl_attr_id
