from fw import Muta, approx, check_no_field
from fw.api import OptDmgCandidateMutated, ValOptions
from tests.opt_dmg import (
    make_eve_dmg_mod,
    make_eve_dmg_mod_mutable,
    make_eve_ship,
    setup_opt_dmg_basics,
)


def test_roll(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.25)
    (eve_base_id,), (eve_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, bonus_range=(1, 1.25))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        candidates_mutated=[
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=2,
                attrs={eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=0.1)}),
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=3,
                attrs={eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=0.6)})],
        budget=10)
    # Verification - bonus 1.2 * 1.15 beats the unlimited module's 1.25, roll 0.1 (1.23) does not
    assert api_result.type_ids == []
    assert api_result.mutated_indexes == [1]
    assert api_result.price == approx(3)
    assert api_result.dps == approx(140.0769)


def test_absolute(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    (eve_base_id,), (eve_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, bonus_range=(1, 1.25))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_mutated=[
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=2,
                attrs={eve_basic_info.bonus_attr_id: 1.38}),
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=1,
                attrs={eve_basic_info.bonus_attr_id: Muta.abs_to_api(val=1.32)})],
        budget=10)
    # Verification - absolute values are converted to rolls, and the fit is left as it was
    assert api_result.mutated_indexes == [0]
    assert api_result.dps == approx(140.0769)
    api_fit.update()
    with check_no_field():
        api_fit.modules.low  # ruff:ignore[useless-expression]


def test_once(client, consts):
    # Each mutated candidate can be used once, unlimited ones fill the rest
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    eve_mod_id = make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1)
    (eve_base_id,), (eve_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, bonus_range=(1, 1.25))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=3)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={eve_mod_id: 1},
        candidates_mutated=[OptDmgCandidateMutated(
            base_type_id=eve_base_id,
            mutator_type_id=eve_mutator_id,
            price=1,
            attrs={eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=1)})],
        budget=10)
    # Verification
    assert api_result.type_ids == [eve_mod_id, eve_mod_id]
    assert api_result.mutated_indexes == [0]
    assert api_result.price == approx(3)
    assert api_result.dps == approx(174.933113)


def test_prefilter(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    (eve_base_id,), (eve_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, bonus_range=(1, 1.25))
    (eve_other_base_id,), (eve_other_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.5, bonus_range=(1, 1.25))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=1)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action - one is filtered out due to mutator failing to apply to base type, another is over
    # budget
    api_result = api_fit.opt_fit_dmg(
        candidates_mutated=[
            OptDmgCandidateMutated(base_type_id=eve_base_id, mutator_type_id=eve_mutator_id, price=1),
            OptDmgCandidateMutated(base_type_id=eve_other_base_id, mutator_type_id=eve_mutator_id, price=1),
            OptDmgCandidateMutated(base_type_id=eve_other_base_id, mutator_type_id=eve_other_mutator_id, price=11)],
        budget=10)
    # Verification - candidate without rolls has the base type's values
    assert api_result.mutated_indexes == [0]
    assert api_result.dps == approx(121.806)


def test_validation(client, consts):
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    (eve_base_id,), (eve_mutator_id,) = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.2, bonus_range=(1, 1.25), cpu=50,
        cpu_range=(0.8, 1.2))
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=2, cpu_output=100)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_mutated=[
            # 60 CPU
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=1,
                attrs={
                    eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=1),
                    eve_basic_info.cpu_attr_id: Muta.roll_to_api(val=1)}),
            # 50 CPU
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=1,
                attrs={
                    eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=0.8),
                    eve_basic_info.cpu_attr_id: Muta.roll_to_api(val=0.5)}),
            # 40 CPU
            OptDmgCandidateMutated(
                base_type_id=eve_base_id,
                mutator_type_id=eve_mutator_id,
                price=1,
                attrs={
                    eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=0.4),
                    eve_basic_info.cpu_attr_id: Muta.roll_to_api(val=0)})],
        budget=10,
        val_options=ValOptions(cpu=True))
    # Verification - the two best ones together need 110 CPU
    assert api_result.mutated_indexes == [0, 2]
    assert api_result.dps == approx(194.603111)


def test_parallel(client, consts):
    # Mutated candidates of one mutated type made of different base types and mutators, mixed with
    # unlimited ones; enough combinations to be split into chunks; both budget and CPU decide the
    # result
    eve_basic_info = setup_opt_dmg_basics(client=client, consts=consts)
    unlimited_specs = [(1.05, 1, 15), (1.15, 2, 25), (1.25, 5, 35)]
    eve_mod_ids = [
        make_eve_dmg_mod(client=client, basic_info=eve_basic_info, consts=consts, bonus=bonus, cpu=cpu)
        for bonus, _, cpu in unlimited_specs]
    eve_base_ids, eve_mutator_ids = make_eve_dmg_mod_mutable(
        client=client, basic_info=eve_basic_info, consts=consts, bonus=1.1, bonus_range=(0.95, 1.15), cpu=30,
        cpu_range=(0.7, 1.5), base_count=2, mutator_count=3)
    eve_ship_id = make_eve_ship(client=client, basic_info=eve_basic_info, low_slots=4, cpu_output=110)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.set_ship(type_id=eve_ship_id)
    eve_basic_info.add_turret(api_fit=api_fit, consts=consts)
    # Rolls of bonus and CPU, and price
    mutated_specs = [
        (0, 0, 1), (0.37, 0.61, 1.7), (0.74, 0.22, 2.4), (0.11, 0.83, 3.1), (0.48, 0.44, 3.8), (0.85, 0.05, 4.5),
        (0.22, 0.66, 5.2), (0.59, 0.27, 5.9), (0.96, 0.88, 1.6), (0.33, 0.49, 2.3), (0.7, 0.1, 3), (0.07, 0.71, 3.7)]
    candidates_mutated = [
        OptDmgCandidateMutated(
            base_type_id=eve_base_ids[i % 2],
            mutator_type_id=eve_mutator_ids[i % 3],
            price=price,
            attrs={
                eve_basic_info.bonus_attr_id: Muta.roll_to_api(val=bonus_roll),
                eve_basic_info.cpu_attr_id: Muta.roll_to_api(val=cpu_roll)})
        for i, (bonus_roll, cpu_roll, price) in enumerate(mutated_specs)]
    # Action
    api_result = api_fit.opt_fit_dmg(
        candidates_unlimited={
            eve_mod_id: spec[1] for eve_mod_id, spec in zip(eve_mod_ids, unlimited_specs, strict=True)},
        candidates_mutated=candidates_mutated,
        budget=9,
        val_options=ValOptions(cpu=True))
    # Verification
    assert api_result.type_ids == [eve_mod_ids[2]]
    assert sorted(api_result.mutated_indexes) == [2, 8]
    assert api_result.price == approx(9)
    assert api_result.dps == approx(173.619612)
    # Fit is left as it was
    api_fit.update()
    with check_no_field():
        api_fit.modules.low  # ruff:ignore[useless-expression]
