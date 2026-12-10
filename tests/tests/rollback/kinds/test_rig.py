from fw import approx, check_no_field
from fw.api import AddMode, MoveMode
from tests.rollback.kinds import rollback_batch, setup_mod_basics


def test_add(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id)
    with check_no_field():
        api_fit.update().rigs  # ruff:ignore[useless-expression]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(100)


def test_add_append(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id, add_mode=AddMode.append())
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2


def test_add_equip(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - rig takes the free slot
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id, add_mode=AddMode.equip())
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2


def test_add_insert(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - rig shifts everything after it, hole included
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id, add_mode=AddMode.insert(pos=0))
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2


def test_add_replace(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig1_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig2_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig1 = api_fit.add_rig(type_id=eve_rig1_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig1_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - new rig removes the old one
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig2_id, add_mode=AddMode.replace(pos=2))
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_remove(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_rig.id)
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig.id]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)


def test_remove_remove(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - removal shifts everything after the rig, hole included
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_rig1.id, rm_mode=consts.ApiRmMode.remove)
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_remove_free(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - removal of the last rig trims the hole before it
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_rig3.id, rm_mode=consts.ApiRmMode.free)
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_move_shift(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    # Action & verification - first rig goes past the rack end, the rest shift into its place
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_rig(item_id=api_rig1.id, move=MoveMode.shift(pos=5))
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id, None, api_rig4.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig4.update().pos == 3


def test_move_swap(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - rigs swap places, then the first rig goes past the rack end
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_rig(item_id=api_rig1.id, move=MoveMode.swap(pos=2))
        api_sol_batch.change_rig(item_id=api_rig1.id, move=MoveMode.swap(pos=4))
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 2


def test_change(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_rig1_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_rig2_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_rig = api_fit.add_rig(type_id=eve_rig1_id)
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_rig(
            item_id=api_rig.id,
            type_id=eve_rig2_id,
            state=False,
            effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    api_rig.update()
    assert api_rig.type_id == eve_rig1_id
    assert api_rig.state is True
    with check_no_field():
        api_rig.effect_mode_overrides  # ruff:ignore[useless-expression]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
