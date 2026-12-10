from fw import Absent, check_no_field
from fw.api import AddMode, MoveMode


def test_add_append(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id]
    assert api_rig1.update().pos == 0
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=3))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 3
    # Action
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id, None, api_rig3.id, api_rig4.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 3
    assert api_rig4.update().pos == 4


def test_add_equip(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id]
    assert api_rig1.update().pos == 0
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=4))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id, None, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 4
    # Action
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.equip())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig2.id, api_rig4.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 4
    assert api_rig4.update().pos == 2


def test_add_insert(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=0))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id]
    assert api_rig1.update().pos == 0
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=2))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig2.id, None, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    assert api_rig3.update().pos == 5
    # Action
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=2))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, None, api_rig4.id, api_rig2.id, None, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 6
    assert api_rig4.update().pos == 2


def test_add_replace(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id]
    assert api_rig1.update().pos == 0
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig2.id, None, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    assert api_rig3.update().pos == 5
    # Action
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig2.id, api_rig4.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    assert api_rig3.update().pos == 5
    assert api_rig4.update().pos == 3
    # Action
    api_rig5 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, api_rig5.id, api_rig4.id, None, api_rig3.id]
    assert api_rig1.update().pos == 0
    assert api_rig3.update().pos == 5
    assert api_rig4.update().pos == 3
    assert api_rig5.update().pos == 2


def test_add_absent(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    api_fit.add_rig(
        type_id=eve_rig_id,
        add_mode=Absent,
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `add_mode`'})


def test_add_pos_absent(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action & verification
    api_fit.add_rig(
        type_id=eve_rig_id,
        add_mode=AddMode(mode='insert'),
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `pos`'})


def test_add_append_limit(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=998))
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.append())
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None] * 998 + [api_rig1.id, api_rig2.id]
    assert api_rig1.update().pos == 998
    assert api_rig2.update().pos == 999
    # Action & verification
    api_fit.add_rig(
        type_id=eve_rig_id,
        add_mode=AddMode.append(),
        status_code=400,
        json_predicate={
            'code': 'RIG-002',
            'message': f"failed to add rig: fit {api_fit.id} can't have rigs past position 999"})
    assert api_fit.update().rigs.map(lambda r: r.id) == [None] * 998 + [api_rig1.id, api_rig2.id]
    assert api_rig1.update().pos == 998
    assert api_rig2.update().pos == 999


def test_add_equip_limit(client, consts):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_rigs = [api_fit_batch.add_rig(type_id=eve_rig_id, add_mode=AddMode.equip()) for _ in range(1000)]
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [r.id for r in api_rigs]
    # Action & verification
    api_fit.add_rig(
        type_id=eve_rig_id,
        add_mode=AddMode.equip(),
        status_code=400,
        json_predicate={
            'code': 'RIG-002',
            'message': f"failed to add rig: fit {api_fit.id} can't have rigs past position 999"})
    assert api_fit.update().rigs.map(lambda r: r.id) == [r.id for r in api_rigs]
    # Action
    api_rigs[500].remove(rm_mode=consts.ApiRmMode.free)
    api_rig = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.equip())
    # Verification
    assert api_rig.update().pos == 500


def test_add_insert_limit(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=998))
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=0))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == ([api_rig3.id, api_rig1.id] + [None] * 997 + [api_rig2.id])
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 999
    assert api_rig3.update().pos == 0
    # Action & verification
    api_fit.add_rig(
        type_id=eve_rig_id,
        add_mode=AddMode.insert(pos=2),
        status_code=400,
        json_predicate={
            'code': 'RIG-002',
            'message': f"failed to add rig: fit {api_fit.id} can't have rigs past position 999"})
    assert api_fit.update().rigs.map(lambda r: r.id) == ([api_rig3.id, api_rig1.id] + [None] * 997 + [api_rig2.id])
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 999
    assert api_rig3.update().pos == 0


def test_add_limit_batch(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=999))
    # Action & verification
    with api_fit.batch(status_code=400, json_predicate={
            'code': 'RIG-002',
            'message': f"failed to add rig: fit {api_fit.id} can't have rigs past position 999",
            'cmd_index': 1,
    }) as api_fit_batch:
        api_fit_batch.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
        api_fit_batch.add_rig(type_id=eve_rig_id, add_mode=AddMode.append())
    assert api_fit.update().rigs.map(lambda r: r.id) == [None] * 999 + [api_rig.id]
    # Action & verification
    with api_sol.batch(status_code=400, json_predicate={
            'code': 'RIG-002',
            'message': f"failed to add rig: fit {api_fit.id} can't have rigs past position 999",
            'cmd_index': 1,
    }) as api_sol_batch:
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=eve_rig_id, add_mode=AddMode.insert(pos=0))
    assert api_fit.update().rigs.map(lambda r: r.id) == [None] * 999 + [api_rig.id]


def test_add_out_of_range(client):
    # Positions past the last one are clamped to it, negative positions to 0
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=2 ** 64 - 1))
    # Verification
    assert api_rig1.update().pos == 999
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1000))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None] * 999 + [api_rig2.id]
    assert api_rig2.update().pos == 999
    # Action
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=-5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig3.id] + [None] * 998 + [api_rig2.id]
    assert api_rig2.update().pos == 999
    assert api_rig3.update().pos == 0


def test_add_float(client):
    # Floats are rounded, then clamped
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    # Action
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.insert(pos=2.4))
    # Verification
    assert api_rig1.update().pos == 2
    # Action
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2 ** 64))
    # Verification
    assert api_rig2.update().pos == 999
    # Action
    with api_fit.batch() as api_fit_batch:
        api_rig3 = api_fit_batch.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=4.6))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == (
        [None, None, api_rig1.id, None, None, api_rig3.id] + [None] * 993 + [api_rig2.id])
    assert api_rig1.update().pos == 2
    assert api_rig2.update().pos == 999
    assert api_rig3.update().pos == 5


def test_move_swap(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, api_rig2.id, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    # Action
    api_rig1.change_rig(move=MoveMode.swap(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig3.id, None, api_rig2.id, None, api_rig1.id]
    assert api_rig1.update().pos == 5
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 1
    # Action
    api_rig1.change_rig(move=MoveMode.swap(pos=0))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, api_rig3.id, None, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 1
    # Action
    api_rig1.change_rig(move=MoveMode.swap(pos=2))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig3.id, api_rig1.id, api_rig2.id]
    assert api_rig1.update().pos == 2
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 1
    # Action
    api_rig1.change_rig(move=MoveMode.swap(pos=6))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig3.id, None, api_rig2.id, None, None, api_rig1.id]
    assert api_rig1.update().pos == 6
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 1
    # Action
    api_rig1.change_rig(move=MoveMode.swap(pos=6))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig3.id, None, api_rig2.id, None, None, api_rig1.id]
    assert api_rig1.update().pos == 6
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 1


def test_move_shift(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=2))
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    api_rig5 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=4))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig4.id, api_rig5.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 3
    assert api_rig5.update().pos == 4
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=1))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig4.id, api_rig2.id, api_rig3.id, api_rig5.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 2
    assert api_rig3.update().pos == 3
    assert api_rig4.update().pos == 1
    assert api_rig5.update().pos == 4
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig4.id, api_rig5.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 3
    assert api_rig5.update().pos == 4
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=0))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig4.id, api_rig1.id, api_rig2.id, api_rig3.id, api_rig5.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 2
    assert api_rig3.update().pos == 3
    assert api_rig4.update().pos == 0
    assert api_rig5.update().pos == 4
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=6))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig5.id, None, None, api_rig4.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 6
    assert api_rig5.update().pos == 3
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig5.id, None, api_rig4.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 5
    assert api_rig5.update().pos == 3
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig4.id, api_rig5.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 3
    assert api_rig5.update().pos == 4
    # Action
    api_rig4.change_rig(move=MoveMode.shift(pos=3))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        api_rig1.id, api_rig2.id, api_rig3.id, api_rig4.id, api_rig5.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 1
    assert api_rig3.update().pos == 2
    assert api_rig4.update().pos == 3
    assert api_rig5.update().pos == 4


def test_move_out_of_range(client):
    # Positions past the last one are clamped to it
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    # Action
    api_rig1.change_rig(move=MoveMode.shift(pos=5000))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig2.id] + [None] * 998 + [api_rig1.id]
    assert api_rig1.update().pos == 999
    assert api_rig2.update().pos == 0
    # Action
    api_rig2.change_rig(move=MoveMode.swap(pos=5000))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id] + [None] * 998 + [api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 999


def test_move_float(client):
    # Floats are rounded, then clamped
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=0))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    # Action
    api_rig1.change_rig(move=MoveMode.shift(pos=3.4))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig2.id, None, None, api_rig1.id]
    assert api_rig1.update().pos == 3
    assert api_rig2.update().pos == 0
    # Action
    api_rig2.change_rig(move=MoveMode.swap(pos=2.6))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id, None, None, api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 3
    # Action
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.change_rig(item_id=api_rig2.id, move=MoveMode.swap(pos=1e30))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [api_rig1.id] + [None] * 998 + [api_rig2.id]
    assert api_rig1.update().pos == 0
    assert api_rig2.update().pos == 999


def test_move_pos_absent(client):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig = api_fit.add_rig(type_id=eve_rig_id)
    # Action & verification
    api_rig.change_rig(
        move=MoveMode(mode='shift'),
        status_code=400,
        json_predicate={
            'code': 'JSN-001',
            'message': 'Failed to deserialize the JSON body into the target type: missing field `pos`'})
    assert api_rig.update().pos == 0


def test_remove_remove(client, consts):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=5))
    api_rig4 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=6))
    api_rig5 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=7))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        None, api_rig1.id, None, api_rig2.id, None, api_rig3.id, api_rig4.id, api_rig5.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    assert api_rig4.update().pos == 6
    assert api_rig5.update().pos == 7
    # Action
    api_rig4.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [
        None, api_rig1.id, None, api_rig2.id, None, api_rig3.id, api_rig5.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    assert api_rig5.update().pos == 6
    # Action
    api_rig5.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, api_rig2.id, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    # Action
    api_rig2.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig3.update().pos == 4
    # Action
    api_rig3.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id]
    assert api_rig1.update().pos == 1
    # Action
    api_rig1.remove(rm_mode=consts.ApiRmMode.remove)
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.rigs  # ruff:ignore[useless-expression]


def test_remove_free(client, consts):
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, api_rig2.id, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    # Action
    api_rig2.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, None, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig3.update().pos == 5
    # Action
    api_rig3.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id]
    assert api_rig1.update().pos == 1
    # Action
    api_rig1.remove(rm_mode=consts.ApiRmMode.free)
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.rigs  # ruff:ignore[useless-expression]


def test_remove_absent(client):
    # Equivalent of free
    eve_rig_id = client.mk_eve_item()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_rig1 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=1))
    api_rig2 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=3))
    api_rig3 = api_fit.add_rig(type_id=eve_rig_id, add_mode=AddMode.replace(pos=5))
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, api_rig2.id, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig2.update().pos == 3
    assert api_rig3.update().pos == 5
    # Action
    api_rig2.remove()
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id, None, None, None, api_rig3.id]
    assert api_rig1.update().pos == 1
    assert api_rig3.update().pos == 5
    # Action
    api_rig3.remove()
    # Verification
    assert api_fit.update().rigs.map(lambda r: r.id) == [None, api_rig1.id]
    assert api_rig1.update().pos == 1
    # Action
    api_rig1.remove()
    # Verification
    api_fit.update()
    with check_no_field():
        api_fit.rigs  # ruff:ignore[useless-expression]
