from fw import approx, check_no_field


def test_data_skill_affected(client, consts):
    # Nothing but a skill itself can modify it, data which tries to is reported
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.char,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_skill_id = client.mk_eve_skill(attrs={eve_affectee_attr_id: 100})
    eve_implant1_id = client.mk_eve_item(attrs={eve_affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_implant2_id = client.mk_eve_item(attrs={eve_affectee_attr_id: 100})
    # Action
    api_src = client.create_source()
    # Verification
    assert api_src.warnings.adg_conversion_aux == [
        f'effect d{eve_effect_id} has modifiers which may attempt to modify skills']
    # Action
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    api_fit.add_implant(type_id=eve_implant1_id)
    api_implant2 = api_fit.add_implant(type_id=eve_implant2_id)
    # Verification
    assert api_skill.update().attrs[eve_affectee_attr_id].modified == approx(100)
    assert api_implant2.update().attrs[eve_affectee_attr_id].modified == approx(120)


def test_data_skill_unusable_modifier(client, consts):
    # A skill can modify itself and what belongs to its fit, modifiers which need more are reported
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_local_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_local_effect_id = client.mk_eve_effect(mod_info=[eve_local_mod])
    eve_tgt_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.tgt,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_tgt_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.target, mod_info=[eve_tgt_mod])
    eve_skill1_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_local_effect_id, eve_tgt_effect_id])
    eve_skill2_id = client.mk_eve_skill(
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_tgt_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    # Action
    api_src = client.create_source()
    # Verification
    assert api_src.warnings.adg_conversion_aux == [
        f'effect d{eve_tgt_effect_id} is used by 2 skills, which are unable to apply some of its modifiers']
    # Action
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill1 = api_fit.add_skill(type_id=eve_skill1_id, level=5)
    api_fit.add_skill(type_id=eve_skill2_id, level=5)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_ship.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill1.id


def test_ids(client, consts):
    # Skills and other items share one ID space
    eve_skill1_id = client.mk_eve_skill()
    eve_skill2_id = client.mk_eve_skill()
    eve_implant_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit1 = api_sol.create_fit()
    api_fit2 = api_sol.create_fit()
    api_skill1 = api_fit1.add_skill(type_id=eve_skill1_id, level=1)
    api_implant1 = api_fit1.add_implant(type_id=eve_implant_id)
    api_skill2 = api_fit2.add_skill(type_id=eve_skill1_id, level=2)
    api_skill3 = api_fit1.add_skill(type_id=eve_skill2_id, level=3)
    api_implant2 = api_fit2.add_implant(type_id=eve_implant_id)
    # Verification
    api_items = [api_skill1, api_implant1, api_skill2, api_skill3, api_implant2]
    assert len({i.id for i in api_items}) == 5
    assert api_skill1.update().level == 1
    assert api_skill1.fit_id == api_fit1.id
    assert api_skill2.update().level == 2
    assert api_skill2.fit_id == api_fit2.id
    assert api_skill3.update().level == 3
    assert api_skill3.fit_id == api_fit1.id
    assert api_fit1.update().skills.keys() == {api_skill1.id, api_skill3.id}
    assert api_fit2.update().skills.keys() == {api_skill2.id}
    # Action
    api_skill1.remove()
    # Verification
    api_skill1.update(status_code=404)
    assert api_skill2.update().level == 2
    assert api_skill3.update().level == 3
    assert api_implant1.update().type_id == eve_implant_id
    assert api_fit1.update().skills.keys() == {api_skill3.id}
    # Action
    api_skill4 = api_fit1.add_skill(type_id=eve_skill1_id, level=4)
    api_implant3 = api_fit1.add_implant(type_id=eve_implant_id)
    # Verification
    api_items = [api_implant1, api_skill2, api_skill3, api_implant2, api_skill4, api_implant3]
    assert len({i.id for i in api_items}) == 6
    assert api_skill4.update().level == 4
    assert api_implant3.update().kind == consts.ApiItemKind.implant
    assert api_fit1.update().skills.keys() == {api_skill3.id, api_skill4.id}


def test_level_switch_loaded(client, consts):
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_affector_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_item_id = client.mk_eve_skill(attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_skill(type_id=eve_item_id, level=5)
    # Verification
    api_item.update()
    assert api_item.level == 5
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(500)
    api_mod = api_item.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_item.id).one()
    assert api_mod.op == consts.ApiModOp.post_mul
    assert api_mod.initial_str == approx(5)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(5)
    # Action
    api_item.change_skill(level=3)
    # Verification
    api_item.update()
    assert api_item.level == 3
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(300)
    api_mod = api_item.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_item.id).one()
    assert api_mod.op == consts.ApiModOp.post_mul
    assert api_mod.initial_str == approx(3)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(3)


def test_level_switch_not_loaded(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d2])
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2], id_=consts.EveAttr.skill_level)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_mul,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(datas=[eve_d2], mod_info=[eve_mod])
    eve_item_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_skill(datas=[eve_d2], id_=eve_item_id, attrs={eve_affectee_attr_id: 100}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_skill(type_id=eve_item_id, level=5)
    # Verification
    api_item.update()
    assert api_item.level == 5
    with check_no_field():
        api_item.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_item.update()
    assert api_item.level == 5
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(500)
    api_mod = api_item.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_item.id).one()
    assert api_mod.op == consts.ApiModOp.post_mul
    assert api_mod.initial_str == approx(5)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(5)
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    api_item.update()
    assert api_item.level == 5
    with check_no_field():
        api_item.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_item.change_skill(level=3)
    # Verification
    api_item.update()
    assert api_item.level == 3
    with check_no_field():
        api_item.attrs  # ruff:ignore[useless-expression]
    with check_no_field():
        api_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_item.update()
    assert api_item.level == 3
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(300)
    api_mod = api_item.mods.find_by_affector_item(
        affectee_attr_id=eve_affectee_attr_id,
        affector_item_id=api_item.id).one()
    assert api_mod.op == consts.ApiModOp.post_mul
    assert api_mod.initial_str == approx(3)
    assert api_mod.stacking_mult is None
    assert api_mod.applied_str == approx(3)


def test_level_switch_between_reads(client, consts):
    # A level change clears what the skill affects only if something was calculated with the skill
    # since the last change. Check values after level changes with and without reads between them
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr1_id = client.mk_eve_attr()
    eve_affectee_attr2_id = client.mk_eve_attr()
    eve_own_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.pre_mul,
        affector_attr_id=eve_level_attr_id,
        affectee_attr_id=eve_affector_attr_id)
    eve_ship_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr1_id)
    eve_implant_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.char,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr2_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_own_mod, eve_ship_mod, eve_implant_mod])
    eve_skill1_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 5}, eff_ids=[eve_effect_id])
    eve_skill2_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 10}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr1_id: 100})
    eve_implant_id = client.mk_eve_item(attrs={eve_affectee_attr2_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_implant = api_fit.add_implant(type_id=eve_implant_id)
    api_skill1 = api_fit.add_skill(type_id=eve_skill1_id, level=1)
    api_skill2 = api_fit.add_skill(type_id=eve_skill2_id, level=1)
    # Action - nothing was read since the skills were added
    api_skill1.change_skill(level=2)
    api_skill1.change_skill(level=4)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(132)
    # Action - only one of two items affected by the skills was read
    api_skill1.change_skill(level=5)
    api_skill2.change_skill(level=3)
    # Verification
    assert api_implant.update().attrs[eve_affectee_attr2_id].modified == approx(162.5)
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(162.5)
    # Action - several changes without reads, the first of them after a read
    api_skill1.change_skill(level=0)
    api_skill1.change_skill(level=3)
    api_skill2.change_skill(level=0)
    api_skill1.change_skill(level=2)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(110)
    # Action - the other item was not read since several changes ago
    api_skill2.change_skill(level=5)
    api_skill2.change_skill(level=4)
    # Verification
    assert api_implant.update().attrs[eve_affectee_attr2_id].modified == approx(154)
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(154)
    # Action - changes of a disabled skill, and of a skill after it was enabled back
    api_skill1.change_skill(state=False)
    api_skill1.change_skill(level=5)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(140)
    # Action
    api_skill1.change_skill(state=True)
    api_skill1.change_skill(level=1)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr1_id].modified == approx(147)
    assert api_implant.update().attrs[eve_affectee_attr2_id].modified == approx(147)


def test_duplicate_loaded(client, consts):
    eve_level_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_item_id = client.mk_eve_skill(attrs={eve_level_attr_id: 0})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_skill(type_id=eve_item_id, level=3)
    # Verification
    api_item.update()
    assert api_item.level == 3
    assert api_item.attrs[eve_level_attr_id].modified == 3
    api_fit.update()
    assert len(api_fit.skills) == 1
    assert api_item.id in api_fit.skills
    # Action & verification - nothing should've changed
    api_fit.add_skill(type_id=eve_item_id, level=4, status_code=400, json_predicate={
        'code': 'SKL-002',
        'message':
            f'failed to add skill: skill {eve_item_id} already exists on fit {api_fit.id}, '
            f'item {api_item.id} has the same type ID'})
    api_item.update()
    assert api_item.level == 3
    assert api_item.attrs[eve_level_attr_id].modified == 3
    api_fit.update()
    assert len(api_fit.skills) == 1
    assert api_item.id in api_fit.skills


def test_duplicate_not_loaded(client, consts):
    client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_item_id = client.alloc_item_id()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_skill(type_id=eve_item_id, level=3)
    # Verification
    api_item.update()
    assert api_item.level == 3
    with check_no_field():
        api_item.attrs  # ruff:ignore[useless-expression]
    api_fit.update()
    assert len(api_fit.skills) == 1
    assert api_item.id in api_fit.skills
    # Action & verification - nothing should've changed
    api_fit.add_skill(type_id=eve_item_id, level=4, status_code=400, json_predicate={
        'code': 'SKL-002',
        'message':
            f'failed to add skill: skill {eve_item_id} already exists on fit {api_fit.id}, '
            f'item {api_item.id} has the same type ID'})
    api_item.update()
    assert api_item.level == 3
    with check_no_field():
        api_item.attrs  # ruff:ignore[useless-expression]
    api_fit.update()
    assert len(api_fit.skills) == 1
    assert api_item.id in api_fit.skills


def test_level_modification(client, consts):
    # Check that modifications of skill attribute are completely ignored
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.skill_level)
    eve_affector_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_assign,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_item_id = client.mk_eve_skill(attrs={eve_affector_attr_id: 4, eve_affectee_attr_id: 0}, eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_skill(type_id=eve_item_id, level=5)
    # Verification
    api_item.update()
    assert api_item.level == 5
    assert api_item.attrs[eve_affectee_attr_id].base == approx(0)
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(5)
    with check_no_field():
        api_item.mods  # ruff:ignore[useless-expression]
    # Action
    api_item.change_skill(level=3)
    # Verification
    api_item.update()
    assert api_item.level == 3
    assert api_item.attrs[eve_affectee_attr_id].base == approx(0)
    assert api_item.attrs[eve_affectee_attr_id].modified == approx(3)
    with check_no_field():
        api_item.mods  # ruff:ignore[useless-expression]


def test_level_float(client):
    # Floats are rounded, then clamped
    eve_skill_id = client.mk_eve_skill()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=2.4)
    # Verification
    assert api_skill.update().level == 2
    # Action
    api_skill.change_skill(level=3.6)
    # Verification
    assert api_skill.update().level == 4
    # Action
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.change_skill(item_id=api_skill.id, level=7.5)
    # Verification
    assert api_skill.update().level == 5
    # Action
    with api_sol.batch() as api_sol_batch:
        api_sol_batch.change_skill(item_id=api_skill.id, level=-1.5)
    # Verification
    assert api_skill.update().level == 0


def test_not_skill_type(client, consts):
    # Only item types which are detected as skills do something when they are used as skills
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_item_id = client.mk_eve_item(
        cat_id=consts.EveItemCat.implant,
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_item_id, level=5)
    # Verification
    assert api_ship.update().attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_ship.mods  # ruff:ignore[useless-expression]
    api_skill.update()
    assert api_skill.level == 5
    assert api_skill.attrs[eve_affector_attr_id].modified == approx(20)
    assert api_skill.effects[eve_effect_id].running is False
    # Action
    api_implant = api_fit.add_implant(type_id=eve_item_id)
    # Verification - as an item of its own kind, the type works
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_ship.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_implant.id


def test_src_switch(client, consts):
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_d3 = client.mk_eve_data()
    eve_affector_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_affectee_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2, eve_d3])
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(datas=[eve_d1, eve_d2], mod_info=[eve_mod])
    eve_skill_id = client.alloc_item_id(datas=[eve_d1, eve_d2, eve_d3])
    client.mk_eve_skill(
        datas=[eve_d1],
        id_=eve_skill_id,
        attrs={eve_affector_attr_id: 20},
        eff_ids=[eve_effect_id])
    client.mk_eve_skill(
        datas=[eve_d2],
        id_=eve_skill_id,
        attrs={eve_affector_attr_id: 50},
        eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(datas=[eve_d1, eve_d2, eve_d3], attrs={eve_affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_ship.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill.id
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(150)
    assert api_ship.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill.id
    # Action - skill type is not available
    api_sol.change_src(data=eve_d3)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(100)
    with check_no_field():
        api_ship.mods  # ruff:ignore[useless-expression]
    assert api_skill.update().level == 5
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    api_ship.update()
    assert api_ship.attrs[eve_affectee_attr_id].modified == approx(120)
    assert api_ship.mods[eve_affectee_attr_id].one().affectors.one().item_id == api_skill.id
