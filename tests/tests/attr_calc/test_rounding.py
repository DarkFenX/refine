from itertools import permutations

from fw import Default, approx


def get_values_simple(*, client, attr_id, base_values):
    eve_attr_id = client.mk_eve_attr(id_=attr_id)
    eve_item_ids = [client.mk_eve_item(attrs={eve_attr_id: base_value}) for base_value in base_values]
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_items = [api_fit.add_implant(type_id=eve_item_id) for eve_item_id in eve_item_ids]
    return [api_item.update().attrs[eve_attr_id].modified for api_item in api_items]


def get_value_simple(*, client, attr_id, base_value):
    return get_values_simple(client=client, attr_id=attr_id, base_values=[base_value])[0]


def get_values_modified(*, client, consts, attr_id, base_value, percents):
    # Values of an attribute for all orders its modifiers can be added in
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=attr_id)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_implant_ids = [
        client.mk_eve_implant(attrs={eve_affector_attr_id: percent}, eff_ids=[eve_effect_id])
        for percent in percents]
    eve_ship_id = client.mk_eve_ship(attrs={eve_affectee_attr_id: base_value})
    client.create_sources()
    api_sol = client.create_sol()
    values = set()
    for ordered_eve_implant_ids in permutations(eve_implant_ids):
        api_fit = api_sol.create_fit()
        api_ship = api_fit.set_ship(type_id=eve_ship_id)
        for eve_implant_id in ordered_eve_implant_ids:
            api_fit.add_implant(type_id=eve_implant_id)
        values.add(api_ship.update().attrs[eve_affectee_attr_id].modified)
    return values


def test_cpu_down(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu, base_value=2.3333) == 2.33


def test_cpu_up(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu, base_value=2.6666) == 2.67


def test_cpu_modified(client, consts):
    eve_affector_attr_id = client.mk_eve_attr()
    eve_affectee_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.item,
        op=consts.EveModOp.post_percent,
        affector_attr_id=eve_affector_attr_id,
        affectee_attr_id=eve_affectee_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    eve_item_id = client.mk_eve_item(
        attrs={eve_affector_attr_id: 20.005, eve_affectee_attr_id: 1.9444},
        eff_ids=[eve_effect_id])
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_item = api_fit.add_implant(type_id=eve_item_id)
    # Verification
    api_item.update()
    assert api_item.attrs[eve_affectee_attr_id].modified == 2.33
    api_mod = api_item.mods[eve_affectee_attr_id].find_by_affector_item(affector_item_id=api_item.id).one()
    assert api_mod.applied_str == approx(20.005)


def test_cpu_output(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.cpu_output, base_value=2.6666) == 2.67


def test_power(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.power, base_value=2.6666) == 2.67


def test_power_output(client, consts):
    assert get_value_simple(client=client, attr_id=consts.EveAttr.power_output, base_value=2.6666) == 2.67


def test_other(client):
    assert get_value_simple(client=client, attr_id=Default, base_value=2.6666) == approx(2.6666)


def test_cpu_half(client, consts):
    # Halves go down; values which are close to a half but not on it are rounded as usual
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.cpu,
        base_values=[2.345, 2.375, 2.345001, 2.344999, 0, -2.345]) == [2.34, 2.37, 2.35, 2.34, 0, -2.35]


def test_cpu_output_half(client, consts):
    # Halves go up; values which are close to a half but not on it are rounded as usual
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.cpu_output,
        base_values=[2.345, 2.365, 2.345001, 2.344999, 0, -2.345]) == [2.35, 2.37, 2.35, 2.34, 0, -2.34]


def test_power_half(client, consts):
    # Halves go down; values which are close to a half but not on it are rounded as usual
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.power,
        base_values=[2.345, 2.375, 2.345001, 2.344999, 0, -2.345]) == [2.34, 2.37, 2.35, 2.34, 0, -2.35]


def test_power_output_half(client, consts):
    # Halves go up; values which are close to a half but not on it are rounded as usual
    assert get_values_simple(
        client=client,
        attr_id=consts.EveAttr.power_output,
        base_values=[2.345, 2.365, 2.345001, 2.344999, 0, -2.345]) == [2.35, 2.37, 2.35, 2.34, 0, -2.34]


def test_half_use_modified(client, consts):
    # Exact value is 10.395, 280mm howitzer with a skill and a rig drawback
    assert get_values_modified(
        client=client,
        consts=consts,
        attr_id=consts.EveAttr.power,
        base_value=11,
        percents=[-10, 5]) == {10.39}


def test_half_output_modified(client, consts):
    # Exact value is 639.975; without regard for float errors, it would end up on different sides of
    # the half, depending on order of modifiers
    assert get_values_modified(
        client=client,
        consts=consts,
        attr_id=consts.EveAttr.power_output,
        base_value=420,
        percents=[25, 6, 15]) == {639.98}


def test_half_skill(client, consts):
    # Attributes of skills are calculated separately from all the other items
    eve_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power)
    eve_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.power_output)
    eve_skill_id = client.mk_eve_skill(attrs={eve_use_attr_id: 2.345, eve_output_attr_id: 2.345})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_skill = api_fit.add_skill(type_id=eve_skill_id, level=5)
    # Verification
    api_skill.update()
    assert api_skill.attrs[eve_use_attr_id].modified == 2.34
    assert api_skill.attrs[eve_output_attr_id].modified == 2.35
