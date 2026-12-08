"""
Reactive armor hardeners and reactive shield hardeners are simulated independently from each other.
Here, we test that they do not interfere when they are used together - on the same fit, or even as
two effects of the same item.
"""

from fw import approx
from tests.features.reactive_hardener import make_eve_rah, make_eve_rsh, make_eve_ship, setup_reactive_basics


def test_same_fit(client, consts):
    # Each hardener adapts to damage which passes through resists of its own layer
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rah_id = make_eve_rah(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        armor_resos=(0.5, 0.65, 0.75, 0.9),
        shield_resos=(0.64, 0.63, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rah = api_fit.add_module(type_id=eve_rah_id, state=consts.ApiModuleState.active)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.925)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.82)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.655)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.60125)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.615)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.5895)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_rsh.change_module(state=consts.ApiModuleState.online)
    # Verification - RAH results are not affected by RSH being stopped
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.925)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.82)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.655)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.60125)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.615)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.5895)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.64)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.63)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_rsh.change_module(state=consts.ApiModuleState.active)
    api_rah.change_module(state=consts.ApiModuleState.online)
    # Verification - and the other way around
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.85)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.85)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.85)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.85)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.65)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.75)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.9)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)


def test_ship_res_changed(client, consts):
    # Change of ship resists on one layer changes only results of hardener of this layer
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rah_id = make_eve_rah(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        armor_resos=(0.5, 0.65, 0.59, 0.51),
        shield_resos=(0.64, 0.63, 0.6, 0.5))
    eve_res_boost_attr_id = client.mk_eve_attr()
    eve_armor_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.armor_res_em_attr_id)
    eve_armor_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_armor_rig_mod])
    eve_armor_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_armor_rig_effect_id])
    eve_shield_rig_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_res_boost_attr_id,
        affectee_attr_id=eve_basic_info.shield_res_em_attr_id)
    eve_shield_rig_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=[eve_shield_rig_mod])
    eve_shield_rig_id = client.mk_eve_item(attrs={eve_res_boost_attr_id: -30}, eff_ids=[eve_shield_rig_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rah = api_fit.add_module(type_id=eve_rah_id, state=consts.ApiModuleState.active)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.94)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.76)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.76)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.94)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.47)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.494)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.4484)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.4794)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_armor_rig_id)
    # Verification - only RAH has readapted
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.715)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.79)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.895)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.35)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.46475)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.4661)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.45645)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_fit.add_rig(type_id=eve_shield_rig_id)
    # Verification - now RSH has readapted too
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.715)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.79)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.895)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.715)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.76)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.925)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.35)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.46475)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.4661)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.45645)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.448)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.45045)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.456)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.4625)


def test_dmg_profile_changed(client, consts):
    # Damage profile is shared, so its change makes hardeners of both kinds readapt
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_rah_id = make_eve_rah(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_rsh_id = make_eve_rsh(client=client, basic_info=eve_basic_info, resos=(0.85, 0.85, 0.85, 0.85), shift_amount=6)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        armor_resos=(0.5, 0.65, 0.75, 0.9),
        shield_resos=(1, 0.8, 0.6, 0.5))
    eve_implant_attr_id = client.mk_eve_attr()
    eve_implant_mods = [
        client.mk_eve_effect_mod(
            func=consts.EveModFunc.loc,
            loc=consts.EveModLoc.ship,
            op=consts.EveModOp.post_percent,
            affector_attr_id=eve_implant_attr_id,
            affectee_attr_id=attr_id)
        for attr_id in (
            eve_basic_info.armor_res_em_attr_id,
            eve_basic_info.armor_res_therm_attr_id,
            eve_basic_info.armor_res_kin_attr_id,
            eve_basic_info.armor_res_expl_attr_id,
            eve_basic_info.shield_res_em_attr_id,
            eve_basic_info.shield_res_therm_attr_id,
            eve_basic_info.shield_res_kin_attr_id,
            eve_basic_info.shield_res_expl_attr_id)]
    eve_implant_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.passive, mod_info=eve_implant_mods)
    eve_implant_id = client.mk_eve_item(attrs={eve_implant_attr_id: -10}, eff_ids=[eve_implant_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 0, 0))
    api_fit.add_implant(type_id=eve_implant_id)
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rah = api_fit.add_module(type_id=eve_rah_id, state=consts.ApiModuleState.active)
    api_rsh = api_fit.add_module(type_id=eve_rsh_id, state=consts.ApiModuleState.active)
    # Verification
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.53)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.53)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(1)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(1)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.265)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.3445)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.75)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.9)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.53)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.424)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_fit.change(reactive_incoming_dps=(0, 0, 1, 1))
    # Verification
    api_rah.update()
    assert api_rah.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(1)
    assert api_rah.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.53)
    assert api_rah.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.53)
    api_rsh.update()
    assert api_rsh.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(1)
    assert api_rsh.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.53)
    assert api_rsh.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.53)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.65)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.3975)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.477)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(1)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.8)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.318)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.265)


def test_same_item(client, consts):
    # No real item has both effects, but nothing prevents it. In this case each effect adapts its
    # own set of item attributes
    eve_basic_info = setup_reactive_basics(client=client, consts=consts)
    eve_module_id = client.mk_eve_item(
        attrs={
            eve_basic_info.armor_res_em_attr_id: 0.85,
            eve_basic_info.armor_res_therm_attr_id: 0.85,
            eve_basic_info.armor_res_kin_attr_id: 0.85,
            eve_basic_info.armor_res_expl_attr_id: 0.85,
            eve_basic_info.shield_res_em_attr_id: 0.85,
            eve_basic_info.shield_res_therm_attr_id: 0.85,
            eve_basic_info.shield_res_kin_attr_id: 0.85,
            eve_basic_info.shield_res_expl_attr_id: 0.85,
            eve_basic_info.res_shift_attr_id: 6,
            eve_basic_info.cycle_time_attr_id: 10000},
        eff_ids=[eve_basic_info.rah_effect_id, eve_basic_info.rsh_effect_id],
        defeff_id=eve_basic_info.rah_effect_id)
    eve_ship_id = make_eve_ship(
        client=client,
        basic_info=eve_basic_info,
        armor_resos=(0.5, 0.65, 0.75, 0.9),
        shield_resos=(0.64, 0.63, 0.6, 0.5))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit(reactive_incoming_dps=(1, 1, 1, 1))
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_module = api_fit.add_module(
        type_id=eve_module_id,
        state=consts.ApiModuleState.active,
        effect_modes={eve_basic_info.rsh_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_module.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.925)
    assert api_module.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.82)
    assert api_module.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.655)
    assert api_module.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_module.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_module.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_module.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.60125)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.615)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.5895)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
    # Action
    api_module.change_module(effect_modes={eve_basic_info.rsh_effect_id: consts.ApiEffMode.force_stop})
    # Verification - shield effect is stopped, armor effect keeps its results
    api_module.update()
    assert api_module.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(1)
    assert api_module.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.925)
    assert api_module.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.82)
    assert api_module.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.655)
    assert api_module.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.85)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.60125)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.615)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.5895)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.64)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.63)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.6)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.5)
    # Action
    api_module.change_module(
        state=consts.ApiModuleState.online,
        effect_modes={eve_basic_info.rsh_effect_id: consts.ApiEffMode.force_run})
    # Verification - and the other way around
    api_module.update()
    assert api_module.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.85)
    assert api_module.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.79)
    assert api_module.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.805)
    assert api_module.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.835)
    assert api_module.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.97)
    api_ship.update()
    assert api_ship.attrs[eve_basic_info.armor_res_em_attr_id].modified == approx(0.5)
    assert api_ship.attrs[eve_basic_info.armor_res_therm_attr_id].modified == approx(0.65)
    assert api_ship.attrs[eve_basic_info.armor_res_kin_attr_id].modified == approx(0.75)
    assert api_ship.attrs[eve_basic_info.armor_res_expl_attr_id].modified == approx(0.9)
    assert api_ship.attrs[eve_basic_info.shield_res_em_attr_id].modified == approx(0.5056)
    assert api_ship.attrs[eve_basic_info.shield_res_therm_attr_id].modified == approx(0.50715)
    assert api_ship.attrs[eve_basic_info.shield_res_kin_attr_id].modified == approx(0.501)
    assert api_ship.attrs[eve_basic_info.shield_res_expl_attr_id].modified == approx(0.485)
