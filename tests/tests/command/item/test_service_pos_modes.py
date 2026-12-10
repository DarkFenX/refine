from fw import Absent, check_no_field
from fw.api import AddMode, MoveMode


def test_add_append(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id]
    assert api_service1.update().pos == 0
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=3))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, api_service2.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 3
    # Action
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, None, api_service3.id, api_service4.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 3
    assert api_service4.update().pos == 4


def test_add_equip(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id]
    assert api_service1.update().pos == 0
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=4))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, None, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 4
    # Action
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service4.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 4
    assert api_service4.update().pos == 2


def test_add_insert(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=0))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id]
    assert api_service1.update().pos == 0
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=2))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, None, api_service2.id, None, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    assert api_service3.update().pos == 5
    # Action
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=2))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, None, api_service4.id, api_service2.id, None, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 6
    assert api_service4.update().pos == 2


def test_add_replace(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id]
    assert api_service1.update().pos == 0
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, None, api_service2.id, None, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    assert api_service3.update().pos == 5
    # Action
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, None, api_service2.id, api_service4.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    assert api_service3.update().pos == 5
    assert api_service4.update().pos == 3
    # Action
    api_service5 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, None, api_service5.id, api_service4.id, None, api_service3.id]
    assert api_service1.update().pos == 0
    assert api_service3.update().pos == 5
    assert api_service4.update().pos == 3
    assert api_service5.update().pos == 2


def test_add_absent(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    api_fit.add_service(
        type_id=eve_service_id,
        add_mode=Absent,
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `add_mode`'})


def test_add_pos_absent(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    api_fit.add_service(
        type_id=eve_service_id,
        add_mode=AddMode(mode='insert'),
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `pos`'})


def test_add_append_limit(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=998))
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None] * 998 + [api_service1.id, api_service2.id]
    assert api_service1.update().pos == 998
    assert api_service2.update().pos == 999
    # Action & verification
    api_fit.add_service(
        type_id=eve_service_id,
        add_mode=AddMode.append(),
        status_code=400,
        json_predicate={
            'code': 'SVC-002',
            'message': f"failed to add service: fit {api_fit.id} can't have services past position 999"})
    assert api_fit.update().services.map(lambda s: s.id) == [None] * 998 + [api_service1.id, api_service2.id]
    assert api_service1.update().pos == 998
    assert api_service2.update().pos == 999


def test_add_equip_limit(client, consts):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_services = [
            api_fit_batch.add_service(type_id=eve_service_id, add_mode=AddMode.equip())
            for _ in range(1000)]
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [s.id for s in api_services]
    # Action & verification
    api_fit.add_service(
        type_id=eve_service_id,
        add_mode=AddMode.equip(),
        status_code=400,
        json_predicate={
            'code': 'SVC-002',
            'message': f"failed to add service: fit {api_fit.id} can't have services past position 999"})
    assert api_fit.update().services.map(lambda s: s.id) == [s.id for s in api_services]
    # Action
    api_services[500].remove(rm_mode=consts.ApiRmMode.free)
    api_service = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.equip())
    # Verification
    assert api_service.update().pos == 500


def test_add_insert_limit(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=998))
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=0))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == (
        [api_service3.id, api_service1.id] + [None] * 997 + [api_service2.id])
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 999
    assert api_service3.update().pos == 0
    # Action & verification
    api_fit.add_service(
        type_id=eve_service_id,
        add_mode=AddMode.insert(pos=2),
        status_code=400,
        json_predicate={
            'code': 'SVC-002',
            'message': f"failed to add service: fit {api_fit.id} can't have services past position 999"})
    assert api_fit.update().services.map(lambda s: s.id) == (
        [api_service3.id, api_service1.id] + [None] * 997 + [api_service2.id])
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 999
    assert api_service3.update().pos == 0


def test_add_limit_batch(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=999))
    # Action & verification
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'SVC-002',
            'message': f"failed to add service: fit {api_fit.id} can't have services past position 999",
            'cmd_index': 1,
    }) as api_fit_batch:
        api_fit_batch.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
        api_fit_batch.add_service(type_id=eve_service_id, add_mode=AddMode.append())
    assert api_fit.update().services.map(lambda s: s.id) == [None] * 999 + [api_service.id]
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'SVC-002',
            'message': f"failed to add service: fit {api_fit.id} can't have services past position 999",
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
        api_sol_batch.add_service(fit_id=api_fit.id, type_id=eve_service_id, add_mode=AddMode.insert(pos=0))
    assert api_fit.update().services.map(lambda s: s.id) == [None] * 999 + [api_service.id]


def test_add_out_of_range(client):
    # Positions past the last one are clamped to it, negative positions to 0
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=2 ** 64 - 1))
    # Verification
    assert api_service1.update().pos == 999
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1000))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None] * 999 + [api_service2.id]
    assert api_service2.update().pos == 999
    # Action
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=-5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service3.id] + [None] * 998 + [api_service2.id]
    assert api_service2.update().pos == 999
    assert api_service3.update().pos == 0


def test_add_float(client):
    # Floats are rounded, then clamped
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.insert(pos=2.4))
    # Verification
    assert api_service1.update().pos == 2
    # Action
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2 ** 64))
    # Verification
    assert api_service2.update().pos == 999
    # Action
    with api_fit.batch() as api_fit_batch:
        api_service3 = api_fit_batch.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=4.6))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == (
        [None, None, api_service1.id, None, None, api_service3.id] + [None] * 993 + [api_service2.id])
    assert api_service1.update().pos == 2
    assert api_service2.update().pos == 999
    assert api_service3.update().pos == 5


def test_move_swap(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    # Action
    api_service1.change_service(move=MoveMode.swap(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service3.id, None, api_service2.id, None, api_service1.id]
    assert api_service1.update().pos == 5
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 1
    # Action
    api_service1.change_service(move=MoveMode.swap(pos=0))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, api_service3.id, None, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 1
    # Action
    api_service1.change_service(move=MoveMode.swap(pos=2))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service3.id, api_service1.id, api_service2.id]
    assert api_service1.update().pos == 2
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 1
    # Action
    api_service1.change_service(move=MoveMode.swap(pos=6))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service3.id, None, api_service2.id, None, None, api_service1.id]
    assert api_service1.update().pos == 6
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 1
    # Action
    api_service1.change_service(move=MoveMode.swap(pos=6))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service3.id, None, api_service2.id, None, None, api_service1.id]
    assert api_service1.update().pos == 6
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 1


def test_move_shift(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=2))
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    api_service5 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=4))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service4.id, api_service5.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 3
    assert api_service5.update().pos == 4
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=1))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service4.id, api_service2.id, api_service3.id, api_service5.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 2
    assert api_service3.update().pos == 3
    assert api_service4.update().pos == 1
    assert api_service5.update().pos == 4
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service4.id, api_service5.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 3
    assert api_service5.update().pos == 4
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=0))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service4.id, api_service1.id, api_service2.id, api_service3.id, api_service5.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 2
    assert api_service3.update().pos == 3
    assert api_service4.update().pos == 0
    assert api_service5.update().pos == 4
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=6))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service5.id, None, None, api_service4.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 6
    assert api_service5.update().pos == 3
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service5.id, None, api_service4.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 5
    assert api_service5.update().pos == 3
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service4.id, api_service5.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 3
    assert api_service5.update().pos == 4
    # Action
    api_service4.change_service(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        api_service1.id, api_service2.id, api_service3.id, api_service4.id, api_service5.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 1
    assert api_service3.update().pos == 2
    assert api_service4.update().pos == 3
    assert api_service5.update().pos == 4


def test_move_out_of_range(client):
    # Positions past the last one are clamped to it
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    # Action
    api_service1.change_service(move=MoveMode.shift(pos=5000))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service2.id] + [None] * 998 + [api_service1.id]
    assert api_service1.update().pos == 999
    assert api_service2.update().pos == 0
    # Action
    api_service2.change_service(move=MoveMode.swap(pos=5000))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id] + [None] * 998 + [api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 999


def test_move_float(client):
    # Floats are rounded, then clamped
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=0))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    # Action
    api_service1.change_service(move=MoveMode.shift(pos=3.4))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service2.id, None, None, api_service1.id]
    assert api_service1.update().pos == 3
    assert api_service2.update().pos == 0
    # Action
    api_service2.change_service(move=MoveMode.swap(pos=2.6))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id, None, None, api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 3
    # Action
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.change_service(item_id=api_service2.id, move=MoveMode.swap(pos=1e30))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [api_service1.id] + [None] * 998 + [api_service2.id]
    assert api_service1.update().pos == 0
    assert api_service2.update().pos == 999


def test_move_pos_absent(client):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service = api_fit.add_service(type_id=eve_service_id)
    # Action & verification
    api_service.change_service(
        move=MoveMode(mode='shift'),
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `pos`'})
    assert api_service.update().pos == 0


def test_remove_remove(client, consts):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=5))
    api_service4 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=6))
    api_service5 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=7))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id, api_service4.id, api_service5.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    assert api_service4.update().pos == 6
    assert api_service5.update().pos == 7
    # Action
    api_service4.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id, api_service5.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    assert api_service5.update().pos == 6
    # Action
    api_service5.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    # Action
    api_service2.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id, None, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service3.update().pos == 4
    # Action
    api_service3.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id]
    assert api_service1.update().pos == 1
    # Action
    api_service1.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.services  # ruff:ignore[useless-expression]


def test_remove_free(client, consts):
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    # Action
    api_service2.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id, None, None, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service3.update().pos == 5
    # Action
    api_service3.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id]
    assert api_service1.update().pos == 1
    # Action
    api_service1.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.services  # ruff:ignore[useless-expression]


def test_remove_absent(client):
    # Equivalent of free
    eve_service_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_service1 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=1))
    api_service2 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=3))
    api_service3 = api_fit.add_service(type_id=eve_service_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [
        None, api_service1.id, None, api_service2.id, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service2.update().pos == 3
    assert api_service3.update().pos == 5
    # Action
    api_service2.remove()
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id, None, None, None, api_service3.id]
    assert api_service1.update().pos == 1
    assert api_service3.update().pos == 5
    # Action
    api_service3.remove()
    # Verification
    assert api_fit.update().services.map(lambda s: s.id) == [None, api_service1.id]
    assert api_service1.update().pos == 1
    # Action
    api_service1.remove()
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.services  # ruff:ignore[useless-expression]
