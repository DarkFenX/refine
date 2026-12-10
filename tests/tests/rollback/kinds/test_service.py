from fw import approx, check_no_field
from fw.api import AddMode, MoveMode
from tests.rollback.kinds import rollback_batch, setup_mod_basics


def test_add(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, state=consts.ApiServiceState.offline)
    with check_no_field():
        api_fit.update().services  # ruff:ignore[useless-expression]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(100)


def test_add_append(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, add_mode=AddMode.append())
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2


def test_add_equip(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - service takes the free slot
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, add_mode=AddMode.equip())
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2


def test_add_insert(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - service shifts everything after it, hole included
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, add_mode=AddMode.insert(pos=0))
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2


def test_add_replace(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service1_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_service2_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_service1 = api_fit.add_service(type_id=eve_service1_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service1_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - new service removes the old one
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service2_id, add_mode=AddMode.replace(pos=2))
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_remove(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_service = api_fit.add_service(type_id=eve_service_id, state=consts.ApiServiceState.offline)
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_service.id)
    assert api_fit.update().services.map(lambda s: s.id) == [api_service.id]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)


def test_remove_remove(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - removal shifts everything after the service, hole included
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_service1.id, rm_mode=consts.ApiRmMode.remove)
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_remove_free(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)
    # Action & verification - removal of the last service trims the hole before it
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.remove_item(item_id=api_service3.id, rm_mode=consts.ApiRmMode.free)
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(144)


def test_move_shift(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    # Action & verification - first service goes past the rack end, the rest shift into its place
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_service(item_id=api_service1.id, move=MoveMode.shift(pos=5))
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, api_service2.id, None, api_service4.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service4.update().pos == 3


def test_move_swap(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Action & verification - services swap places, then the first service goes past the rack end
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_service(item_id=api_service1.id, move=MoveMode.swap(pos=2))
        api_sol_batch.change_service(item_id=api_service1.id, move=MoveMode.swap(pos=4))
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 2


def test_change(client, consts):
    eve_basic_info = setup_mod_basics(client=client, consts=consts)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_basic_info.ship_mod])
    eve_service1_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 20}, eff_ids=[eve_effect_id])
    eve_service2_id = client.mk_eve_item(attrs={eve_basic_info.affector_attr_id: 50}, eff_ids=[eve_effect_id])
    eve_ship_id = client.mk_eve_ship(attrs={eve_basic_info.affectee_attr_id: 100})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_ship = api_fit.set_ship(type_id=eve_ship_id)
    api_service = api_fit.add_service(type_id=eve_service1_id, state=consts.ApiServiceState.offline)
    # Verification
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
    # Action & verification
    with rollback_batch(api_sol=api_sol) as api_sol_batch:
        api_sol_batch.change_service(
            item_id=api_service.id,
            type_id=eve_service2_id,
            state=consts.ApiServiceState.disabled,
            effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    api_service.update()
    assert api_service.type_id == eve_service1_id
    assert api_service.state == consts.ApiServiceState.offline
    with check_no_field():
        api_service.effect_mode_overrides  # ruff:ignore[useless-expression]
    assert api_ship.update().attrs[eve_basic_info.affectee_attr_id].modified == approx(120)
