from fw import approx


def test_charge_affects_module(client, consts):
    # Equal modules with equal charges share values, and each charge modifies its own module; then
    # one module gets another charge and no charge, which separates it from the other module
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.own_srq,
        loc=consts.EveModLoc.char,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge1_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 10},
        eff_ids=[eve_charge_effect_id],
        srqs={eve_srq_id: 1})
    eve_charge2_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 25},
        eff_ids=[eve_charge_effect_id],
        srqs={eve_srq_id: 1})
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=4)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(140)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(140)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(110)
    # Action
    api_module2.change_module(charge_type_id=eve_charge2_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(125)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(150)
    # Action
    api_module2.change_module(charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(110)
    # Action
    api_module2.change_module(charge_type_id=None)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module2.change_module(charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(110)


def test_module_affects_charge(client, consts):
    # Equal modules with equal charges share values, and each module modifies its own charge; then
    # one module gets another charge and no charge, which separates it from the other module
    eve_srq_id = client.mk_eve_item()
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_skill_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc_srq,
        loc=consts.EveModLoc.ship,
        srq=eve_srq_id,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_skill_effect_id = client.mk_eve_effect(mod_info=[eve_skill_mod])
    eve_skill_id = client.mk_eve_skill(eff_ids=[eve_skill_effect_id])
    eve_module_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_module_effect_id = client.mk_eve_effect(mod_info=[eve_module_mod])
    eve_module_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 10},
        eff_ids=[eve_module_effect_id],
        srqs={eve_srq_id: 1})
    eve_charge1_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    eve_charge2_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 50})
    eve_ship_id = client.mk_eve_ship()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2)
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=4)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(140)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(140)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    # Action
    api_module2.change_module(charge_type_id=eve_charge2_id)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(55)
    # Action
    api_skill.change_skill(level=2)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(60)
    # Action
    api_module2.change_module(charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    # Action
    api_module2.change_module(charge_type_id=None)
    api_skill.change_skill(level=2)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_module2.change_module(charge_type_id=eve_charge1_id)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_skill.change_skill(level=1)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(110)


def test_charge_effect_mode(client, consts):
    # Equal modules share values only while effect modes of their charges are equal
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_charge_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_module_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_module2.charge.change_charge(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module2.charge.change_charge(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_module1.update().attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().attrs[eve_affectee_attr_id].modified == approx(120)


def test_module_effect_mode(client, consts):
    # Equal charges share values only while effect modes of their modules are equal
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_charge_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    eve_module_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    # Action
    api_module2.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(100)
    # Action
    api_module2.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.full_compliance})
    # Verification
    assert api_module1.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_module2.update().charge.attrs[eve_affectee_attr_id].modified == approx(120)


def test_mod_info(client, consts):
    # Equal modules with equal charges share values, but modifications of each list its own
    # module or charge as affector
    eve_module_affector_attr_id = client.mk_eve_attr()
    eve_module_affectee_attr_id = client.mk_eve_attr()
    eve_charge_affector_attr_id = client.mk_eve_attr()
    eve_charge_affectee_attr_id = client.mk_eve_attr()
    eve_module_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_module_affector_attr_id,
        affectee_attr_id=eve_charge_affectee_attr_id)
    eve_module_effect_id = client.mk_eve_effect(mod_info=[eve_module_mod])
    eve_module_id = client.mk_eve_item(
        attrs={eve_module_affector_attr_id: 10, eve_module_affectee_attr_id: 100},
        eff_ids=[eve_module_effect_id])
    eve_charge_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.other,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_charge_affector_attr_id,
        affectee_attr_id=eve_module_affectee_attr_id)
    eve_charge_effect_id = client.mk_eve_effect(mod_info=[eve_charge_mod])
    eve_charge_id = client.mk_eve_item(
        attrs={eve_charge_affector_attr_id: 20, eve_charge_affectee_attr_id: 100},
        eff_ids=[eve_charge_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, charge_type_id=eve_charge_id)
    # Verification
    api_module1.update()
    assert api_module1.attrs[eve_module_affectee_attr_id].modified == approx(120)
    assert api_module1.charge.attrs[eve_charge_affectee_attr_id].modified == approx(110)
    api_module2.update()
    assert api_module2.attrs[eve_module_affectee_attr_id].modified == approx(120)
    assert api_module2.charge.attrs[eve_charge_affectee_attr_id].modified == approx(110)
    api_mod = api_module1.mods[eve_module_affectee_attr_id].one()
    assert api_mod.affectors.one().item_id == api_module1.charge.id
    api_mod = api_module2.mods[eve_module_affectee_attr_id].one()
    assert api_mod.affectors.one().item_id == api_module2.charge.id
    api_mod = api_module1.charge.mods[eve_charge_affectee_attr_id].one()
    assert api_mod.affectors.one().item_id == api_module1.id
    api_mod = api_module2.charge.mods[eve_charge_affectee_attr_id].one()
    assert api_mod.affectors.one().item_id == api_module2.id
