from fw import approx


def test_same_item_attr_different_effects(client, consts):
    # Tested on 2026-12-29, EY-1005 implant increases virus coherence of dual-action analyzers (with
    # two different skill requirements) like Zeugma 2 times via different effects (130 + 5 + 5 =
    # 140). The very same scenario, but with modifications coming from e.g. a rig, gets those
    # deduplicated.
    eve_srq1_id = client.mk_eve_item()
    eve_srq2_id = client.mk_eve_item()
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(stackable=True)
    eve_mod1 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq1_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect1_id = client.mk_eve_effect(mod_info=[eve_mod1])
    eve_mod2 = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq2_id,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect2_id = client.mk_eve_effect(mod_info=[eve_mod2])
    eve_skill1_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect1_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 50}, eff_ids=[eve_effect2_id])
    eve_implant_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
        attrs={eve_affector_attr_id: 5},
        eff_ids=[eve_effect1_id, eve_effect2_id])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affectee_attr_id: 30},
        srqs={eve_srq1_id: 1, eve_srq2_id: 1})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_fit.add_skill(type_id=eve_skill2_id, level=5)
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_module = api_fit.add_module(type_id=eve_module_id)
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(140)
    assert len(api_module.mods[eve_affectee_attr_id]) == 4
    api_mods = [
        m for m in api_module.mods[eve_affectee_attr_id]
        if m.affectors.one().item_id == api_implant.id]
    assert len(api_mods) == 2
    for api_mod in api_mods:
        assert api_mod.op == consts.ApiModOp.mod_add
        assert api_mod.initial_str == approx(5)
        assert api_mod.applied_str == approx(5)
        assert api_mod.affectors.one().attr_id == eve_affector_attr_id
    # Action
    api_implant.change_implant(effect_modes={eve_effect1_id: consts.ApiEffMode.force_stop})
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(135)
    # Action
    api_implant.remove()
    # Verification
    api_module.update()
    assert api_module.attrs[eve_affectee_attr_id].modified == approx(130)
