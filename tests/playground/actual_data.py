"""
Just collection of methods to test with real data from time to time.
"""

import json
import typing
from pathlib import Path
from time import time

from fw import approx
from fw.api import (
    AddMode,
    FitStatsOptions,
    OptDmgCandidateMutated,
    StatCapSrcKinds,
    StatsOptionCapDelta,
    StatsOptionCapSim,
    StatsOptionFitDmg,
    StatsOptionJump,
    ValOptions,
)

if typing.TYPE_CHECKING:
    from fw.api.types.item import Item
    from fw.api.types.opt import FitOptDmgResult
    from fw.eve.containers import EveStrings

SCRIPT_DIR_PATH = Path(__file__).resolve().absolute().parent
PHOBOS_BASE_PATH = Path('~', 'Desktop', 'phobos_tq_en-us').expanduser()


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_attr_calc(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_fit_batch.set_ship(type_id=11184)  # Crusader
        # ruff:ignore[commented-out-code]
        # api_fit_batch.add_module(
        #     type_id=4403,
        #     rack=consts.Rack.low,
        #     state=consts.ApiModuleState.active)
    iterations = 3000000
    print()  # ruff:ignore[print]
    print('starting attr-calc benchmark')  # ruff:ignore[print]
    before = time()
    api_sol.benchmark(command={'type': 'attr_calc', 'fit_id': api_fit.id, 'type_id': 1306, 'iterations': iterations})
    after = time()
    print('done with attr-calc benchmark')  # ruff:ignore[print]
    delta = after - before
    ips = iterations / delta
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {ips:.2f} iterations per second')


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_stats(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())

    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_src_fit = api_sol.create_fit()
    with api_src_fit.batch() as api_src_fit_batch:
        api_src_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_src_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_src_fit_batch.add_implant(type_id=13231)  # TD-603
        api_src_fit_batch.add_implant(type_id=10228)  # SM-703
        api_src_fit_batch.add_implant(type_id=24663)  # Zor hyperlink
        api_src_fit_batch.add_implant(type_id=13244)  # SS-903
        api_src_fit_batch.add_implant(type_id=13219)  # LP-1003
        api_src_fit_batch.add_booster(type_id=28674)  # Synth drop
        api_src_fit_batch.add_booster(type_id=28672)  # Synth crash
        api_src_fit_batch.add_booster(type_id=45999)  # Pyro 2
        # NTyphoon
        api_src_fit_batch.set_ship(type_id=32311, coordinates=(0, 0, 0), movement=(0, 0, 1))
        # T2 800mms with hail
        for _ in range(4):
            api_src_fit_batch.add_module(
                type_id=2929,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=12779)
        # T2 torpedo launchers with EM rages
        for _ in range(4):
            api_src_fit_batch.add_module(
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=24523)
        # Enduring 500MN
        api_src_fit_batch.add_module(type_id=5945, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 med cap booster with navy 800
        api_src_fit_batch.add_module(
            type_id=2024,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # T2 EM hardener
        api_src_fit_batch.add_module(type_id=2301, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 scram
        api_src_fit_batch.add_module(type_id=448, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 multispec
        api_src_fit_batch.add_module(type_id=2281, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 DC
        api_src_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 gyrostabs
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=519, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 BCS'
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=22291, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 DDAs
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=4405, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 therm rig
        api_src_fit_batch.add_rig(type_id=26436)
        # T1 CDFEs
        for _ in range(2):
            api_src_fit_batch.add_rig(type_id=26088)
        # T2 ogres
        for _ in range(5):
            api_src_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.engaging)
        # T2 ogres
        for _ in range(3):
            api_src_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.in_bay)

    api_tgt_fit = api_sol.create_fit()
    with api_tgt_fit.batch() as api_tgt_fit_batch:
        api_tgt_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_tgt_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # Nightmare
        api_tgt_ship = api_tgt_fit_batch.set_ship(type_id=17736, coordinates=(0, 20000, 0), movement=(180, 0, 1))
        # T2 AB
        api_tgt_fit_batch.add_module(type_id=12068, rack=consts.Rack.mid, state=consts.ApiModuleState.active)

    iterations = 1000000
    print()  # ruff:ignore[print]
    print('starting stats benchmark')  # ruff:ignore[print]
    before = time()
    api_sol.benchmark(command={
        'type': 'stats',
        'fit_id': api_src_fit.id,
        'projectee_item_id': api_tgt_ship.id,
        'iterations': iterations})
    after = time()
    print('done with stats benchmark')  # ruff:ignore[print]
    delta = after - before
    ips = iterations / delta
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {ips:.2f} iterations per second')


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_cap_sim(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol()

    api_fit = api_sol.create_fit()
    api_fit_turrets = []
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_fit_batch.add_implant(type_id=19540)  # HG snake alpha
        api_fit_batch.add_implant(type_id=19551)  # HG snake beta
        api_fit_batch.add_implant(type_id=19553)  # HG snake gamma
        api_fit_batch.add_implant(type_id=19554)  # HG snake delta
        api_fit_batch.add_implant(type_id=19555)  # HG snake epsilon
        api_fit_batch.add_implant(type_id=19556)  # HG snake omega
        api_fit_batch.add_implant(type_id=16004)  # EM-705
        api_fit_batch.add_implant(type_id=24663)  # Zor hyperlink
        api_fit_batch.add_implant(type_id=19687)  # SS-905
        api_fit_batch.add_implant(type_id=19694)  # LE-1005
        api_fit_batch.add_booster(type_id=28678)  # Synth frentix
        api_fit_batch.add_booster(type_id=9950)  # Std blue pill
        api_fit_batch.add_booster(type_id=46000)  # Pyro 3
        # NM
        api_nm = api_fit_batch.set_ship(type_id=17736, coordinates=(0, 0, 0), movement=(0, 0, 1))
        # T2 mega pulses with conflag
        api_fit_turrets.extend(api_fit_batch.add_module(
            type_id=3057,
            rack=consts.Rack.high,
            state=consts.ApiModuleState.active,
            charge_type_id=12816) for _ in range(4))
        # X-type heavy neut
        api_fit_batch.add_module(type_id=37631, rack=consts.Rack.high, state=consts.ApiModuleState.active)
        # A-type med neut
        api_fit_batch.add_module(type_id=37627, rack=consts.Rack.high, state=consts.ApiModuleState.active)
        # Pith X-type XLSB
        api_fit_batch.add_module(type_id=19208, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # TS heavy cap booster
        api_fit_batch.add_module(
            type_id=14174,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=41490)
        # TS point
        api_fit_batch.add_module(type_id=14248, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # Gist X-type AB
        api_fit_batch.add_module(type_id=18676, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # FN web
        api_fit_batch.add_module(type_id=17559, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # MJD
        api_fit_batch.add_module(type_id=4383, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # Pithum C-type multispec
        api_fit_batch.add_module(type_id=4349, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 DC
        api_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # TS heat sinks
        for _ in range(3):
            api_fit_batch.add_module(type_id=13943, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 nanos
        for _ in range(2):
            api_fit_batch.add_module(type_id=2605, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        api_fit_batch.add_rig(type_id=26388)  # T2 locus
        api_fit_batch.add_rig(type_id=26436)  # T2 EM rig
        api_fit_batch.add_rig(type_id=26322)  # T2 hyper
        # T2 hornets
        for _ in range(5):
            api_fit_batch.add_drone(type_id=2466, state=consts.ApiMinionState.engaging)
        # T2 warriors
        for _ in range(5):
            api_fit_batch.add_drone(type_id=2488, state=consts.ApiMinionState.in_bay)
        # EC lights
        for _ in range(5):
            api_fit_batch.add_drone(type_id=23707, state=consts.ApiMinionState.in_bay)

    api_basi_fit = api_sol.create_fit()
    with api_basi_fit.batch() as api_basi_fit_batch:
        api_basi_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_basi_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # Basi
        api_basi_fit_batch.set_ship(type_id=11985, coordinates=(0, 0, 0), movement=(0, 0, 1))
        # LETs
        for _ in range(3):
            api_basi_fit_batch.add_module(
                type_id=12102,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                proj_item_ids=[api_nm.id])

    api_praxis_fit = api_sol.create_fit()
    with api_praxis_fit.batch() as api_praxis_fit_batch:
        api_praxis_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_praxis_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # Praxis
        api_praxis_fit_batch.set_ship(type_id=47466, coordinates=(0, 0, 0), movement=(0, 0, 1))
        # T2 heavy neuts
        for _ in range(7):
            api_praxis_fit_batch.add_module(
                type_id=12271,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                proj_item_ids=[api_nm.id])

    iterations = 5000
    print()  # ruff:ignore[print]
    print('starting cap sim benchmark')  # ruff:ignore[print]
    before = time()
    api_sol.benchmark(command={
        'type': 'cap_sim',
        'fit_id': api_fit.id,
        'staggers': [False, (True, [t.id for t in api_fit_turrets])],
        'iterations': iterations})
    after = time()
    print('done with cap sim benchmark')  # ruff:ignore[print]
    delta = after - before
    ips = iterations / delta
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {ips:.2f} iterations per second')


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_try_fit_items(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_fit_batch.add_implant(type_id=13231)  # TD-603
        api_fit_batch.add_implant(type_id=10228)  # SM-703
        api_fit_batch.add_implant(type_id=24663)  # Zor hyperlink
        api_fit_batch.add_implant(type_id=13244)  # SS-903
        api_fit_batch.add_implant(type_id=13219)  # LP-1003
        api_fit_batch.add_booster(type_id=28674)  # Synth drop
        api_fit_batch.add_booster(type_id=28672)  # Synth crash
        api_fit_batch.add_booster(type_id=45999)  # Pyro 2
        api_fit_batch.set_ship(type_id=32311)  # NTyphoon
        # T2 800mms with hail
        for _ in range(3):
            api_fit_batch.add_module(
                type_id=2929,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=12779)
        # T2 torpedo launchers with thermal rages
        for _ in range(3):
            api_fit_batch.add_module(
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=2811)
        # Enduring 500MN
        api_fit_batch.add_module(type_id=5945, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 med cap booster with navy 800
        api_fit_batch.add_module(
            type_id=2024,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # T2 EM hardener
        api_fit_batch.add_module(type_id=2301, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 scram
        api_fit_batch.add_module(type_id=448, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 DC
        api_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 gyrostabs
        for _ in range(2):
            api_fit_batch.add_module(type_id=519, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 BCS'
        for _ in range(2):
            api_fit_batch.add_module(type_id=22291, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 DDA
        api_fit_batch.add_module(type_id=4405, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 therm rig
        api_fit_batch.add_rig(type_id=26436)
        # T1 CDFEs
        for _ in range(2):
            api_fit_batch.add_rig(type_id=26088)
        # T2 ogres
        for _ in range(5):
            api_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.engaging)
        # T2 ogres
        for _ in range(2):
            api_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.in_bay)
    api_val = api_fit.validate(options=ValOptions(default=True))
    assert api_val.passed is True
    iterations = 5000
    try_fit_type_ids = get_try_fit_type_ids()
    options = ValOptions(
        default=True,
        drone_bandwidth_current=False,
        fighter_bay_inbay=False).to_dict()
    print()  # ruff:ignore[print]
    # ruff:ignore[print]
    print(f'starting try-fit-items benchmark, trying {len(try_fit_type_ids)} items per iteration')
    before = time()
    api_sol.benchmark(command={
        'type': 'try_items',
        'fit_id': api_fit.id,
        'type_ids': try_fit_type_ids,
        'max_count': 1,
        'val_options': options,
        'iterations': iterations})
    after = time()
    print('done with try-fit-items benchmark')  # ruff:ignore[print]
    delta = after - before
    iters_ps = iterations / delta
    items_ps = iters_ps * len(try_fit_type_ids)
    print(  # ruff:ignore[print]
        f'{iterations} iterations done in {delta:.3f} seconds, {iters_ps:.2f} iterations per second,'
        f' {items_ps:.2f} items per second')


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_opt_dmg_crusader(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # High-grade snake set, EM-705, Zor's hyperlink, SS-905
        for eve_implant_id in (19540, 19551, 19553, 19554, 19555, 19556, 16004, 24663, 19687):
            api_fit_batch.add_implant(type_id=eve_implant_id)
        api_fit_batch.add_booster(type_id=15479)  # Standard exile
        api_fit_batch.add_booster(type_id=46000)  # Pyrolancea 3
        api_fit_batch.set_ship(type_id=11184)  # Crusader
        # T2 small focused pulse lasers with scorch
        for _ in range(4):
            api_fit_batch.add_module(
                type_id=3041,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                charge_type_id=12563)
        # Coreli A-type 5MN MWD
        api_fit_batch.add_module(type_id=19325, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # SS scram
        api_fit_batch.add_module(
            type_id=14260,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            mutation=(47731, {6: 6.27, 50: 28.7105, 54: 11208.75}))
        # SAAR with nanite repair paste
        api_fit_batch.add_module(
            type_id=33076,
            rack=consts.Rack.low,
            state=consts.ApiModuleState.active,
            mutation=(47841, {84: 59.9872, 6: 24.0, 50: 4.042, 73: 7120.8, 30: 5.302, 1795: 51180.0}),
            charge_type_id=28668)
        # T2 DC
        api_fit_batch.add_module(
            type_id=2048,
            rack=consts.Rack.low,
            add_mode=AddMode.replace(pos=3),
            state=consts.ApiModuleState.active,
            mutation=(52225, {50: 29.037, 974: 0.49224, 975: 0.6159, 976: 0.5088, 977: 0.57954}))
        api_fit_batch.add_rig(type_id=31460)  # T2 dmg rig
        api_fit_batch.add_rig(type_id=31358)  # T1 ACR
    val_options = ValOptions(cpu=True, powergrid=True, low_slot_count=True)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is True
    candidates_unlimited = {
        2363: 34_900,  # Heat Sink I
        5849: 43_800,  # Extruded Compact Heat Sink
        2364: 808_000,  # Heat Sink II
        1893: 29_000_000,  # 'Basic' Heat Sink
        23902: 51_700_000,  # 'Trebuchet' Heat Sink I
        44111: 200_000_000,  # Tahron's Custom Heat Sink
        15808: 128_000_000,  # Ammatar Navy Heat Sink
        13941: 111_000_000,  # Dark Blood Heat Sink
        94058: 9_500_000,  # Imperial Navy 'Neophyte' Heat Sink
        15810: 67_300_000,  # Imperial Navy Heat Sink
        13943: 85_500_000,  # True Sansha Heat Sink
        14800: 2_600_000_000,  # Brokara's Modified Heat Sink
        14802: 2_840_000_000,  # Tairei's Modified Heat Sink
        94060: 94_500_000,  # Imperial Navy 'Disciple' Heat Sink
        14806: 4_780_000_000,  # Raysere's Modified Heat Sink
        14804: 4_090_000_000,  # Selynne's Modified Heat Sink
        14810: 6_000_000_000,  # Ahremen's Modified Heat Sink
        88265: 5_800_000_000,  # Strategos' Modified Heat Sink
        14808: 6_000_000_000,  # Vizan's Modified Heat Sink
        14812: 11_800_000_000,  # Chelm's Modified Heat Sink
        14814: 11_800_000_000}  # Draclira's Modified Heat Sink
    candidates_mutated = get_muta_candidates(file_name='mutas_heatsink.txt')
    budget = 2_000_000_000
    iterations = 1
    print()  # ruff:ignore[print]
    # ruff:ignore[print]
    print(
        f'starting damage module optimizer benchmark, {len(candidates_unlimited)} non-mutated and'
        f' {len(candidates_mutated)} mutated heat sinks')
    before = time()
    for _ in range(iterations):
        api_result = api_fit.opt_fit_dmg(
            candidates_unlimited=candidates_unlimited,
            candidates_mutated=candidates_mutated,
            budget=budget)
    after = time()
    print('done with damage module optimizer benchmark')  # ruff:ignore[print]
    delta = after - before
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {iterations / delta:.2f} iterations per second')
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True))
    api_dps = api_fit_stats.dmg.one().dps
    # ruff:ignore[print]
    print(
        f'dps {api_dps.em + api_dps.thermal + api_dps.kinetic + api_dps.explosive:.2f}'
        f' -> {api_result.dps:.2f} for {api_result.price / 1000000:.1f}M ISK')
    print_opt_dmg_items(
        api_result=api_result, candidates_unlimited=candidates_unlimited, candidates_mutated=candidates_mutated)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_opt_dmg_leshak(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # High-grade mimesis set, EM-705, Zor's hyperlink, RF-906, WU-1005
        for eve_implant_id in (52917, 52918, 52921, 52919, 52920, 52922, 16004, 24663, 3214, 16249):
            api_fit_batch.add_implant(type_id=eve_implant_id)
        api_fit_batch.add_booster(type_id=28680)  # Synth mindflood
        api_fit_batch.add_booster(type_id=48115)  # Pyrolancea 4
        api_fit_batch.set_ship(type_id=47271)  # Leshak
        # Officer gun
        api_fit_batch.add_module(
            type_id=52240,
            rack=consts.Rack.high,
            state=consts.ApiModuleState.active,
            charge_type_id=47934)
        # Smartbomb
        api_fit_batch.add_module(type_id=9678, rack=consts.Rack.high, state=consts.ApiModuleState.online)
        # Nosf
        api_fit_batch.add_module(
            type_id=14154,
            rack=consts.Rack.high,
            state=consts.ApiModuleState.active,
            mutation=(48425, {50: 46.19, 54: 26256.0, 30: 1791.8, 90: 129.78}))
        # Neut
        api_fit_batch.add_module(
            type_id=23819,
            rack=consts.Rack.high,
            state=consts.ApiModuleState.active,
            mutation=(47830, {6: 338.0, 50: 33.888, 97: 697.92, 54: 23536.0, 30: 2236.32}))
        # Cloak
        api_fit_batch.add_module(type_id=20565, rack=consts.Rack.high, state=consts.ApiModuleState.online)
        # MWD
        api_fit_batch.add_module(
            type_id=19359,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            mutation=(47743, {6: 380.672, 50: 66.72, 30: 2273.7, 554: 316.19, 20: 544.336}))
        # LSEs
        for lse_attrs in (
                {72: 3348.95, 50: 29.9845, 30: 146.985, 983: 30.14},
                {72: 3292.85, 50: 30.7195, 30: 148.98, 983: 36.46}):
            api_fit_batch.add_module(
                type_id=31930,
                rack=consts.Rack.mid,
                state=consts.ApiModuleState.online,
                mutation=(47806, lse_attrs))
        # A-type multispec
        api_fit_batch.add_module(type_id=4347, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # Faction DC
        api_fit_batch.add_module(
            type_id=41200,
            rack=consts.Rack.low,
            state=consts.ApiModuleState.active,
            mutation=(52225, {50: 17.9244, 974: 0.4815625, 975: 0.59662, 976: 0.4705225, 977: 0.4722475}))
        # Domi nanos
        for pos in (6, 7):
            api_fit_batch.add_module(
                type_id=14127,
                rack=consts.Rack.low,
                add_mode=AddMode.replace(pos=pos),
                state=consts.ApiModuleState.online)
        api_fit_batch.add_rig(type_id=26442)  # T2 therm rig
        api_fit_batch.add_rig(type_id=26436)  # T2 EM rig
        api_fit_batch.add_rig(type_id=26322)  # T2 hyper
        # Mutated federation navy gardes
        for garde_attrs in (
                {265: 1572.96, 64: 1.95525, 158: 24240.0, 9: 1110.384, 54: 20562.3, 37: 1.0285e-05, 263: 1267.2,
                 160: 0.03253874},
                {265: 1723.296, 64: 1.9734, 158: 32583.0, 9: 1233.504, 54: 18901.8, 37: 8.4175e-06, 263: 1209.528,
                 160: 0.02531516},
                {265: 2080.992, 64: 1.93842, 158: 25347.0, 9: 1177.776, 54: 19314.9, 37: 1.12615e-05, 263: 1249.056,
                 160: 0.0358727},
                {265: 1811.424, 64: 1.97769, 158: 29775.0, 9: 1173.888, 54: 15629.4, 37: 7.9045e-06, 263: 1326.816,
                 160: 0.02749018}):
            api_fit_batch.add_drone(
                type_id=31886,
                state=consts.ApiMinionState.engaging,
                mutation=(60468, garde_attrs))
        # Caldari navy hornets, imperial navy acolytes, vespas in bay
        for eve_drone_id, count in ((31872, 5), (31864, 5), (23705, 10)):
            for _ in range(count):
                api_fit_batch.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    val_options = ValOptions(cpu=True)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is True
    candidates_unlimited = {
        47908: 1_010_000,  # Entropic Radiation Sink I
        47909: 67_600,  # Compact Entropic Radiation Sink
        47911: 2_110_000,  # Entropic Radiation Sink II
        52244: 378_000_000,  # Veles Entropic Radiation Sink
        52242: 1_700_000_000}  # Zorya's Entropic Radiation Sink
    candidates_mutated = get_muta_candidates(file_name='mutas_radsink.txt')
    budget = 10_000_000_000
    iterations = 1
    print()  # ruff:ignore[print]
    # ruff:ignore[print]
    print(
        f'starting damage module optimizer benchmark, {len(candidates_unlimited)} non-mutated and'
        f' {len(candidates_mutated)} mutated radiation sinks')
    before = time()
    for _ in range(iterations):
        api_result = api_fit.opt_fit_dmg(
            candidates_unlimited=candidates_unlimited,
            candidates_mutated=candidates_mutated,
            budget=budget)
    after = time()
    print('done with damage module optimizer benchmark')  # ruff:ignore[print]
    delta = after - before
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {iterations / delta:.2f} iterations per second')
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True))
    api_dps = api_fit_stats.dmg.one().dps
    # ruff:ignore[print]
    print(
        f'dps {api_dps.em + api_dps.thermal + api_dps.kinetic + api_dps.explosive:.2f}'
        f' -> {api_result.dps:.2f} for {api_result.price / 1000000:.1f}M ISK')
    print_opt_dmg_items(
        api_result=api_result, candidates_unlimited=candidates_unlimited, candidates_mutated=candidates_mutated)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_opt_dmg_rattlesnake(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_fit_batch.add_booster(type_id=10151)  # Improved crash
        api_fit_batch.add_booster(type_id=45999)  # Pyrolancea 2
        api_fit_batch.set_ship(type_id=17918)  # Rattlesnake
        # T2 torpedo launchers with thermal rages
        for _ in range(5):
            api_fit_batch.add_module(
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                charge_type_id=2811)
        # Smartbomb
        api_fit_batch.add_module(type_id=3995, rack=consts.Rack.high, state=consts.ApiModuleState.online)
        # X-type EM and therm hardeners, C-type multispec
        for eve_hardener_id in (19282, 19284, 4349):
            api_fit_batch.add_module(
                type_id=eve_hardener_id,
                rack=consts.Rack.mid,
                state=consts.ApiModuleState.active)
        # Quad LiF 500MN MWD
        api_fit_batch.add_module(type_id=35662, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # RF target painter
        api_fit_batch.add_module(type_id=31944, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 grappler
        api_fit_batch.add_module(type_id=41057, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 cap booster with navy 800
        api_fit_batch.add_module(
            type_id=3578,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # T2 DC
        api_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.active)
        api_fit_batch.add_rig(type_id=26414)  # T2 rigor
        api_fit_batch.add_rig(type_id=26436)  # T2 EM rig
        api_fit_batch.add_rig(type_id=26440)  # T2 kin rig
        # T2 praetors
        for _ in range(2):
            api_fit_batch.add_drone(type_id=2195, state=consts.ApiMinionState.engaging)
        # T2 warriors, berserkers, wardens in bay
        for eve_drone_id, count in ((2488, 5), (2478, 2), (28209, 2)):
            for _ in range(count):
                api_fit_batch.add_drone(type_id=eve_drone_id, state=consts.ApiMinionState.in_bay)
    val_options = ValOptions(cpu=True, powergrid=True, low_slot_count=True)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is True
    candidates_unlimited = {
        12274: 78_900,  # Ballistic Control System I
        16457: 4_990_000,  # Crosslink Compact Ballistic Control System
        22291: 765_000,  # Ballistic Control System II
        21484: 59_700_000,  # 'Full Duplex' Ballistic Control System
        46270: 111_000_000,  # Kaatara's Custom Ballistic Control System
        47447: 23_000_000,  # C3-A 'Hivaa Saitsuo' Ballistic Control System
        15681: 94_300_000,  # Caldari Navy Ballistic Control System
        13935: 112_000_000,  # Domination Ballistic Control System
        13937: 108_000_000,  # Dread Guristas Ballistic Control System
        28563: 300_000_000,  # Khanid Navy Ballistic Control System
        49790: 42_900_000,  # ML-EKP 'Polybolos' Ballistic Control System
        15683: 124_000_000,  # Republic Fleet Ballistic Control System
        14684: 3_500_000_000,  # Kaikka's Modified Ballistic Control System
        14530: 3_310_000_000,  # Mizuro's Modified Ballistic Control System
        47448: 385_000_000,  # C3-X 'Hivaa Saitsuo' Ballistic Control System
        14528: 4_300_000_000,  # Hakim's Modified Ballistic Control System
        14686: 4_020_000_000,  # Thon's Modified Ballistic Control System
        14532: 6_500_000_000,  # Gotan's Modified Ballistic Control System
        14688: 7_640_000_000,  # Vepas' Modified Ballistic Control System
        14690: 14_700_000_000,  # Estamel's Modified Ballistic Control System
        14534: 16_700_000_000,  # Tobias' Modified Ballistic Control System
        4393: 60_700,  # Drone Damage Amplifier I
        41034: 56_700,  # AE-K Compact Drone Damage Amplifier
        4405: 779_000,  # Drone Damage Amplifier II
        33846: 81_000_000,  # Dread Guristas Drone Damage Amplifier
        33842: 111_000_000,  # Federation Navy Drone Damage Amplifier
        33844: 170_000_000,  # Imperial Navy Drone Damage Amplifier
        33848: 120_000_000,  # Sentient Drone Damage Amplifier
        32919: 3_000_000_000,  # Unit D-34343's Modified Drone Damage Amplifier
        32921: 6_250_000_000,  # Unit F-435454's Modified Drone Damage Amplifier
        32923: 7_940_000_000,  # Unit P-343554's Modified Drone Damage Amplifier
        32925: 17_200_000_000}  # Unit W-634's Modified Drone Damage Amplifier
    candidates_mutated = [
        *get_muta_candidates(file_name='mutas_dda.txt'),
        *get_muta_candidates(file_name='mutas_bcs.txt')]
    budget = 300_000_000
    iterations = 1
    print()  # ruff:ignore[print]
    # ruff:ignore[print]
    print(
        f'starting damage module optimizer benchmark, {len(candidates_unlimited)} non-mutated and'
        f' {len(candidates_mutated)} mutated ballistic controls and drone damage amplifiers')
    before = time()
    for _ in range(iterations):
        api_result = api_fit.opt_fit_dmg(
            candidates_unlimited=candidates_unlimited,
            candidates_mutated=candidates_mutated,
            budget=budget)
    after = time()
    print('done with damage module optimizer benchmark')  # ruff:ignore[print]
    delta = after - before
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {iterations / delta:.2f} iterations per second')
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True))
    api_dps = api_fit_stats.dmg.one().dps
    # ruff:ignore[print]
    print(
        f'dps {api_dps.em + api_dps.thermal + api_dps.kinetic + api_dps.explosive:.2f}'
        f' -> {api_result.dps:.2f} for {api_result.price / 1000000:.1f}M ISK')
    print_opt_dmg_items(
        api_result=api_result, candidates_unlimited=candidates_unlimited, candidates_mutated=candidates_mutated)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_benchmark_opt_dmg_nphoon(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_fit_batch.add_implant(type_id=13231)  # TD-603
        api_fit_batch.add_implant(type_id=10228)  # SM-703
        api_fit_batch.add_implant(type_id=24663)  # Zor hyperlink
        api_fit_batch.add_implant(type_id=13244)  # SS-903
        api_fit_batch.add_implant(type_id=13219)  # LP-1003
        api_fit_batch.add_booster(type_id=28674)  # Synth drop
        api_fit_batch.add_booster(type_id=28672)  # Synth crash
        api_fit_batch.add_booster(type_id=45999)  # Pyro 2
        api_fit_batch.set_ship(type_id=32311)  # NTyphoon
        # T2 800mms with hail
        for _ in range(4):
            api_fit_batch.add_module(
                type_id=2929,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                charge_type_id=12779)
        # T2 torpedo launchers with EM rages
        for _ in range(4):
            api_fit_batch.add_module(
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.active,
                charge_type_id=24523)
        # Enduring 500MN
        api_fit_batch.add_module(type_id=5945, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 med cap booster with navy 800
        api_fit_batch.add_module(
            type_id=2024,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # T2 EM hardener
        api_fit_batch.add_module(type_id=2301, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 scram
        api_fit_batch.add_module(type_id=448, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 multispec
        api_fit_batch.add_module(type_id=2281, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 DC
        api_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 ogres
        for _ in range(5):
            api_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.engaging)
        # T2 ogres
        for _ in range(3):
            api_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.in_bay)
    val_options = ValOptions(cpu=True, powergrid=True, low_slot_count=True)
    api_val = api_fit.validate(options=val_options)
    assert api_val.passed is True
    candidates_unlimited = {
        520: 47_300,  # Gyrostabilizer I
        5933: 45_100,  # Counterbalanced Compact Gyrostabilizer
        519: 700_000,  # Gyrostabilizer II
        518: 5_460_000,  # 'Basic' Gyrostabilizer
        21486: 26_900_000,  # 'Kindred' Gyrostabilizer
        44112: 98_000_000,  # Vadari's Custom Gyrostabilizer
        13939: 72_800_000,  # Domination Gyrostabilizer
        15806: 62_500_000,  # Republic Fleet Gyrostabilizer
        14536: 3_250_000_000,  # Mizuro's Modified Gyrostabilizer
        14538: 6_000_000_000,  # Hakim's Modified Gyrostabilizer
        14540: 8_600_000_000,  # Gotan's Modified Gyrostabilizer
        14542: 21_400_000_000,  # Tobias' Modified Gyrostabilizer
        12274: 78_900,  # Ballistic Control System I
        16457: 4_990_000,  # Crosslink Compact Ballistic Control System
        22291: 765_000,  # Ballistic Control System II
        21484: 59_700_000,  # 'Full Duplex' Ballistic Control System
        46270: 111_000_000,  # Kaatara's Custom Ballistic Control System
        47447: 23_000_000,  # C3-A 'Hivaa Saitsuo' Ballistic Control System
        15681: 94_300_000,  # Caldari Navy Ballistic Control System
        13935: 112_000_000,  # Domination Ballistic Control System
        13937: 108_000_000,  # Dread Guristas Ballistic Control System
        28563: 300_000_000,  # Khanid Navy Ballistic Control System
        49790: 42_900_000,  # ML-EKP 'Polybolos' Ballistic Control System
        15683: 124_000_000,  # Republic Fleet Ballistic Control System
        14684: 3_500_000_000,  # Kaikka's Modified Ballistic Control System
        14530: 3_310_000_000,  # Mizuro's Modified Ballistic Control System
        47448: 385_000_000,  # C3-X 'Hivaa Saitsuo' Ballistic Control System
        14528: 4_300_000_000,  # Hakim's Modified Ballistic Control System
        14686: 4_020_000_000,  # Thon's Modified Ballistic Control System
        14532: 6_500_000_000,  # Gotan's Modified Ballistic Control System
        14688: 7_640_000_000,  # Vepas' Modified Ballistic Control System
        14690: 14_700_000_000,  # Estamel's Modified Ballistic Control System
        14534: 16_700_000_000,  # Tobias' Modified Ballistic Control System
        4393: 60_700,  # Drone Damage Amplifier I
        41034: 56_700,  # AE-K Compact Drone Damage Amplifier
        4405: 779_000,  # Drone Damage Amplifier II
        33846: 81_000_000,  # Dread Guristas Drone Damage Amplifier
        33842: 111_000_000,  # Federation Navy Drone Damage Amplifier
        33844: 170_000_000,  # Imperial Navy Drone Damage Amplifier
        33848: 120_000_000,  # Sentient Drone Damage Amplifier
        32919: 3_000_000_000,  # Unit D-34343's Modified Drone Damage Amplifier
        32921: 6_250_000_000,  # Unit F-435454's Modified Drone Damage Amplifier
        32923: 7_940_000_000,  # Unit P-343554's Modified Drone Damage Amplifier
        32925: 17_200_000_000,  # Unit W-634's Modified Drone Damage Amplifier
        # Damage rigs
        26026: 6_837_000,  # Large Bay Loading Accelerator I
        26406: 79_749_091,  # Large Bay Loading Accelerator II
        26030: 8_409_000,  # Large Warhead Calefaction Catalyst I
        26420: 94_775_918,  # Large Warhead Calefaction Catalyst II
        26046: 961_019,  # Large Projectile Burst Aerator I
        26430: 12_310_000,  # Large Projectile Burst Aerator II
        26048: 1_799_905,  # Large Projectile Collision Accelerator I
        26424: 21_760_000,  # Large Projectile Collision Accelerator II
        96138: 1_249_000_000,  # Large Republic Fleet Synchronizer
        96145: 1_345_000_000,  # Large Caldari Navy Synchronizer
        96720: 2_989_000_000,  # Large Dread Guristas Synchronizer
        96726: 2_889_000_000,  # Large Domination Synchronizer
        # Rigs which give CPU and powergrid
        4397: 1_339_257,  # Large Processor Overclocking Unit I
        4401: 14_480_000,  # Large Processor Overclocking Unit II
        25956: 16_579_621,  # Large Ancillary Current Router I
        26370: 182_060_465,  # Large Ancillary Current Router II
        # Modules which give CPU and powergrid
        3887: 19_870,  # Co-Processor I
        8748: 22_531,  # Photonic Upgraded Co-Processor
        3888: 758_789,  # Co-Processor II
        20567: 13_048_333,  # 'Dyad' Co-Processor I
        20569: 23_400_984,  # 'Deuce' Co-Processor I
        14230: 44_260_370,  # Dread Guristas Co-Processor
        15675: 69_410_617,  # Caldari Navy Co-Processor
        14232: 73_329_231,  # Shadow Serpentis Co-Processor
        15677: 114_433_333,  # Federation Navy Co-Processor
        14770: 538_000_000,  # Thon's Modified Co-Processor
        14772: 699_900_000,  # Vepas' Modified Co-Processor
        1353: 15_000,  # Reactor Control Unit I
        8263: 32_067,  # Mark I Compact Reactor Control Unit
        1355: 624_273,  # Reactor Control Unit II
        14130: 13_170_000,  # True Sansha Reactor Control Unit
        14132: 27_955_385,  # Shadow Serpentis Reactor Control Unit
        28776: 97_180_000,  # Syndicate Reactor Control Unit
        1539: 17_320,  # Power Diagnostic System I
        1541: 622_947,  # Power Diagnostic System II
        14136: 21_764_975,  # True Sansha Power Diagnostic System
        14134: 26_002_025,  # Dark Blood Power Diagnostic System
        31952: 33_203_478}  # Caldari Navy Power Diagnostic System
    candidates_mutated = [
        *get_muta_candidates(file_name='mutas_gyro.txt'),
        *get_muta_candidates(file_name='mutas_dda.txt'),
        *get_muta_candidates(file_name='mutas_bcs.txt')]
    budget = 1_000_000_000
    iterations = 1
    print()  # ruff:ignore[print]
    # ruff:ignore[print]
    print(
        f'starting damage optimizer benchmark, {len(candidates_unlimited)} rigs and non-mutated modules, and'
        f' {len(candidates_mutated)} mutated modules')
    before = time()
    for _ in range(iterations):
        api_result = api_fit.opt_fit_dmg(
            candidates_unlimited=candidates_unlimited,
            candidates_mutated=candidates_mutated,
            budget=budget)
    after = time()
    print('done with damage module optimizer benchmark')  # ruff:ignore[print]
    delta = after - before
    # ruff:ignore[print]
    print(f'{iterations} iterations done in {delta:.3f} seconds, {iterations / delta:.2f} iterations per second')
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(dmg=True))
    api_dps = api_fit_stats.dmg.one().dps
    # ruff:ignore[print]
    print(
        f'dps {api_dps.em + api_dps.thermal + api_dps.kinetic + api_dps.explosive:.2f}'
        f' -> {api_result.dps:.2f} for {api_result.price / 1000000:.1f}M ISK')
    print_opt_dmg_items(
        api_result=api_result, candidates_unlimited=candidates_unlimited, candidates_mutated=candidates_mutated)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_try_fit_items_nphoon(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    with api_sol.batch() as api_sol_batch:
        api_fit = api_sol_batch.create_fit()
        api_sol_batch.set_character(fit_id=api_fit.id, type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_sol_batch.add_skill(fit_id=api_fit.id, type_id=eve_skill_id, level=5)
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=13231)  # TD-603
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=10228)  # SM-703
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=24663)  # Zor hyperlink
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=13244)  # SS-903
        api_sol_batch.add_implant(fit_id=api_fit.id, type_id=13219)  # LP-1003
        api_sol_batch.add_booster(fit_id=api_fit.id, type_id=28674)  # Synth drop
        api_sol_batch.add_booster(fit_id=api_fit.id, type_id=28672)  # Synth crash
        api_sol_batch.add_booster(fit_id=api_fit.id, type_id=45999)  # Pyro 2
        api_sol_batch.set_ship(fit_id=api_fit.id, type_id=32311)  # NTyphoon
        # T2 800mms with hail
        for _ in range(3):
            api_sol_batch.add_module(
                fit_id=api_fit.id,
                type_id=2929,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=12779)
        # T2 torpedo launchers with thermal rages
        for _ in range(3):
            api_sol_batch.add_module(
                fit_id=api_fit.id,
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=2811)
        # 500MN
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=5945,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active)
        # T2 med cap booster with navy 800
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=2024,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # EM hard
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=2301,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active)
        # Scram
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=448,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active)
        # DC
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=2048,
            rack=consts.Rack.low,
            state=consts.ApiModuleState.online)
        for _ in range(2):
            # Gyro
            api_sol_batch.add_module(
                fit_id=api_fit.id,
                type_id=519,
                rack=consts.Rack.low,
                state=consts.ApiModuleState.online)
        for _ in range(2):
            # BCS
            api_sol_batch.add_module(
                fit_id=api_fit.id,
                type_id=22291,
                rack=consts.Rack.low,
                state=consts.ApiModuleState.online)
        # T2 DDA
        api_sol_batch.add_module(
            fit_id=api_fit.id,
            type_id=4405,
            rack=consts.Rack.low,
            state=consts.ApiModuleState.online)
        # T2 therm rig
        api_sol_batch.add_rig(fit_id=api_fit.id, type_id=26436)
        # T1 CDFEs
        for _ in range(2):
            api_sol_batch.add_rig(fit_id=api_fit.id, type_id=26088)
        # T2 ogres
        for _ in range(5):
            api_sol_batch.add_drone(fit_id=api_fit.id, type_id=2446, state=consts.ApiMinionState.engaging)
        # T2 ogres
        for _ in range(2):
            api_sol_batch.add_drone(fit_id=api_fit.id, type_id=2446, state=consts.ApiMinionState.in_bay)
    api_val = api_fit.validate(options=ValOptions(default=True))
    assert api_val.passed is True
    try_fit_type_ids = get_try_fit_type_ids()
    type_ids = list(api_fit.try_fit_items(
        type_ids=try_fit_type_ids,
        val_options=ValOptions(default=True, drone_bandwidth_current=False, fighter_bay_inbay=False)))
    print('---')  # ruff:ignore[print]
    # ruff:ignore[print]
    print(f'Sent {len(try_fit_type_ids)} items, received {len(type_ids)} eligible items')
    print_items(type_ids=type_ids, print_types=False)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_stacking(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_fit_m = api_sol.create_fit()
    with api_fit_m.batch() as api_fit_m_batch:
        api_fit_m_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_m_batch.add_skill(type_id=eve_skill_id, level=5)
        api_male = api_fit_m_batch.set_ship(type_id=11186)  # Malediction
    for _ in range(2):
        api_fit_s = api_sol.create_fit()
        with api_fit_s.batch() as api_fit_s_batch:
            api_fit_s_batch.set_character(type_id=1373)
            for eve_skill_id in get_skill_type_ids():
                api_fit_s_batch.add_skill(type_id=eve_skill_id, level=5)
            api_fit_s_batch.set_ship(type_id=640)  # Scorpion
            for _ in range(8):
                api_fit_s_batch.add_module(
                    type_id=1964,
                    rack=consts.Rack.mid,
                    state=consts.ApiModuleState.active,
                    charge_type_id=29011,
                    proj_item_ids=[api_male.id])
    # Actual value captured ingame
    assert api_male.update().attrs[564].modified == approx(5264.18055777, accuracy=9)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_item_attrs(client):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    with api_fit.batch() as api_fit_batch:
        api_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_ship = api_fit_batch.set_ship(type_id=89607)  # Odysseus
    api_attrs_before = api_ship.update().update().attrs
    api_fit.add_fw_effect(type_id=30864)  # C6 magnetar
    api_attrs_after = api_ship.update().attrs
    print_attr_diff(attrs1=api_attrs_before, attrs2=api_attrs_after)


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_stats(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    api_src_fit = api_sol.create_fit()
    with api_src_fit.batch() as api_src_fit_batch:
        api_src_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_src_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        api_src_fit_batch.add_implant(type_id=13231)  # TD-603
        api_src_fit_batch.add_implant(type_id=10228)  # SM-703
        api_src_fit_batch.add_implant(type_id=24663)  # Zor hyperlink
        api_src_fit_batch.add_implant(type_id=13244)  # SS-903
        api_src_fit_batch.add_implant(type_id=13219)  # LP-1003
        api_src_fit_batch.add_booster(type_id=28674)  # Synth drop
        api_src_fit_batch.add_booster(type_id=28672)  # Synth crash
        api_src_fit_batch.add_booster(type_id=45999)  # Pyro 2
        # NTyphoon
        api_src_fit_batch.set_ship(type_id=32311, coordinates=(0, 0, 0), movement=(0, 0, 1))
        # T2 800mms with hail
        for _ in range(4):
            api_src_fit_batch.add_module(
                type_id=2929,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=12779)
        # T2 torpedo launchers with EM rages
        for _ in range(4):
            api_src_fit_batch.add_module(
                type_id=2420,
                rack=consts.Rack.high,
                state=consts.ApiModuleState.overload,
                charge_type_id=24523)
        # Enduring 500MN
        api_src_fit_batch.add_module(type_id=5945, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 med cap booster with navy 800
        api_src_fit_batch.add_module(
            type_id=2024,
            rack=consts.Rack.mid,
            state=consts.ApiModuleState.active,
            charge_type_id=32014)
        # T2 EM hardener
        api_src_fit_batch.add_module(type_id=2301, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 scram
        api_src_fit_batch.add_module(type_id=448, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 multispec
        api_src_fit_batch.add_module(type_id=2281, rack=consts.Rack.mid, state=consts.ApiModuleState.active)
        # T2 DC
        api_src_fit_batch.add_module(type_id=2048, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 gyrostabs
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=519, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 BCS'
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=22291, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 DDAs
        for _ in range(2):
            api_src_fit_batch.add_module(type_id=4405, rack=consts.Rack.low, state=consts.ApiModuleState.online)
        # T2 therm rig
        api_src_fit_batch.add_rig(type_id=26436)
        # T1 CDFEs
        for _ in range(2):
            api_src_fit_batch.add_rig(type_id=26088)
        # T2 ogres
        for _ in range(5):
            api_src_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.engaging)
        # T2 ogres
        for _ in range(3):
            api_src_fit_batch.add_drone(type_id=2446, state=consts.ApiMinionState.in_bay)

    api_tgt_fit = api_sol.create_fit()
    with api_tgt_fit.batch() as api_tgt_fit_batch:
        api_tgt_fit_batch.set_character(type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_tgt_fit_batch.add_skill(type_id=eve_skill_id, level=5)
        # Nightmare
        api_tgt_ship = api_tgt_fit_batch.set_ship(type_id=17736, coordinates=(0, 20000, 0), movement=(180, 0, 1))
        # T2 AB
        api_tgt_fit_batch.add_module(type_id=12068, rack=consts.Rack.mid, state=consts.ApiModuleState.active)

    api_src_fit_stats = api_src_fit.get_stats(options=FitStatsOptions(
        dmg=[StatsOptionFitDmg(projectee_item_id=api_tgt_ship.id)],
        cap_delta=[
            StatsOptionCapDelta(),
            StatsOptionCapDelta(src_kinds=StatCapSrcKinds(default=False, regen=True, cap_injectors=True)),
            StatsOptionCapDelta(src_kinds=StatCapSrcKinds(default=False, consumers=True))],
        cap_sim=[StatsOptionCapSim(cap_perc=1)]))
    print(api_src_fit_stats.dmg.one())  # ruff:ignore[print]
    print(api_src_fit_stats.cap_delta)  # ruff:ignore[print]
    print(api_src_fit_stats.cap_sim.one())  # ruff:ignore[print]


# ruff:ignore[missing-type-function-argument, missing-return-type-undocumented-public-function]
def test_playground(client, consts):
    # ruff:ignore[private-member-access]
    setup_eve_data(client=client, data=client._get_default_eve_data())
    api_sol = client.create_sol(sec_zone=consts.ApiSecZone.hisec)
    with api_sol.batch() as api_sol_batch:
        api_fit = api_sol_batch.create_fit()
        api_sol_batch.set_character(fit_id=api_fit.id, type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_sol_batch.add_skill(fit_id=api_fit.id, type_id=eve_skill_id, level=5)
        # Widow
        api_sol_batch.set_ship(fit_id=api_fit.id, type_id=22436)
        # Blops portal
        api_sol_batch.add_module(fit_id=api_fit.id, type_id=28652, state=consts.ApiModuleState.active)
        # Purifier passenger
        api_fit_psg = api_sol_batch.create_fit()
        api_sol_batch.set_character(fit_id=api_fit_psg.id, type_id=1373)
        for eve_skill_id in get_skill_type_ids():
            api_sol_batch.add_skill(fit_id=api_fit_psg.id, type_id=eve_skill_id, level=5)
        api_sol_batch.set_ship(fit_id=api_fit_psg.id, type_id=12038)
    # Verification
    assert api_fit.validate(options=ValOptions(cloaking_blocked=True)).passed is True
    api_fit_stats = api_fit.get_stats(options=FitStatsOptions(
        jump=[StatsOptionJump(range=5, passenger_fit_ids=[api_fit_psg.id])]))
    print(api_fit_stats.jump)  # ruff:ignore[print]


# ruff:ignore[missing-type-function-argument]
def setup_eve_data(*, client, data) -> None:
    cont_file_map = {
        'types': 'fsd_built/types.json',
        'groups': 'fsd_built/groups.json',
        'typelist': 'fsd_built/typelist.json',
        'dogmaattributes': 'fsd_built/dogmaattributes.json',
        'typedogma': 'fsd_built/typedogma.json',
        'dogmaeffects': 'fsd_built/dogmaeffects.json',
        'fighterabilities': 'fsd_lite/fighterabilities.json',
        'fighterabilitiesbytype': 'fsd_lite/fighterabilitiesbytype.json',
        'dbuffcollections': 'fsd_lite/dbuffcollections.json',
        'spacecomponentsbytype': 'fsd_built/spacecomponentsbytype.json',
        'dynamicitemattributes': 'fsd_built/dynamicitemattributes.json'}

    def hook_data_str(str_data: EveStrings) -> None:
        for cont_name, file in cont_file_map.items():
            setattr(str_data, cont_name, (PHOBOS_BASE_PATH / file).read_text())

    client.create_source(data=data, cleanup_check=False, hook_data_str=hook_data_str)


def get_skill_type_ids() -> list[int]:
    with (SCRIPT_DIR_PATH / 'skill_type_ids.txt').open() as f:
        return [int(line) for line in f.readlines() if line]


def get_try_fit_type_ids() -> list[int]:
    with (SCRIPT_DIR_PATH / 'try_fit_type_ids.txt').open() as f:
        return [int(line) for line in f.readlines() if line]


def get_muta_candidates(*, file_name: str) -> list[OptDmgCandidateMutated]:
    candidates = []
    with (SCRIPT_DIR_PATH / file_name).open() as f:
        for line in f.readlines():
            line = line.strip()  # ruff:ignore[redefined-loop-name]
            if not line or line.startswith('#'):
                continue
            _, base_type_id, mutator_type_id, price, *attrs = line.split()
            candidates.append(OptDmgCandidateMutated(
                base_type_id=int(base_type_id),
                mutator_type_id=int(mutator_type_id),
                price=float(price),
                attrs={int(attr_id): float(value) for attr_id, value in (attr.split(':') for attr in attrs)}))
    return candidates


def print_items(*, type_ids: list[int], print_types: bool = False) -> None:
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'types.json').open() as f:
        item_id_item_name_map = {}
        item_id_group_id_map = {}
        for entry in json.load(f).values():
            item_id_item_name_map[entry['typeID']] = entry['typeName']
            item_id_group_id_map[entry['typeID']] = entry['groupID']
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'groups.json').open() as f:
        group_id_group_name_map = {}
        group_id_category_id_map = {}
        for entry in json.load(f).values():
            group_id_group_name_map[entry['groupID']] = entry['groupName']
            group_id_category_id_map[entry['groupID']] = entry['categoryID']
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'categories.json').open() as f:
        category_id_category_name_map = {}
        for entry in json.load(f).values():
            category_id_category_name_map[entry['categoryID']] = entry['categoryName']
    item_id_group_name_map = {
        item_id: group_id_group_name_map[group_id]
        for item_id, group_id in item_id_group_id_map.items()}
    item_id_category_name_map = {
        item_id: category_id_category_name_map[group_id_category_id_map[group_id]]
        for item_id, group_id in item_id_group_id_map.items()}

    def sorter(item_id: int) -> tuple[str, str, str]:
        return item_id_category_name_map[item_id], item_id_group_name_map[item_id], item_id_item_name_map[item_id]

    if print_types:
        for item_id in sorted(type_ids, key=sorter):
            line = (f'  {item_id_category_name_map[item_id]}'
                    f' / {item_id_group_name_map[item_id]}'
                    f' / {item_id_item_name_map[item_id]}')
            print(line)  # ruff:ignore[print]
    else:
        seen_lines = set()
        for item_id in sorted(type_ids, key=sorter):
            line = f'  {item_id_category_name_map[item_id]} / {item_id_group_name_map[item_id]}'
            if line in seen_lines:
                continue
            seen_lines.add(line)
            print(line)  # ruff:ignore[print]


def print_opt_dmg_items(
        *,
        api_result: FitOptDmgResult,
        candidates_unlimited: dict[int, float],
        candidates_mutated: list[OptDmgCandidateMutated],
) -> None:
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'types.json').open() as f:
        item_id_item_name_map = {entry['typeID']: entry['typeName'] for entry in json.load(f).values()}
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'dogmaattributes.json').open() as f:
        attr_id_attr_name_map = {entry['attributeID']: entry['name'] for entry in json.load(f).values()}
    for type_id in api_result.type_ids:
        price = candidates_unlimited[type_id] / 1000000
        print(f'  {item_id_item_name_map[type_id]}: {price:.1f}M')  # ruff:ignore[print]
    for index in api_result.mutated_indexes:
        candidate = candidates_mutated[index]
        base_name = item_id_item_name_map[candidate.base_type_id]
        mutator_name = item_id_item_name_map[candidate.mutator_type_id]
        attrs = ', '.join(f'{attr_id_attr_name_map[i]} {v:.6g}' for i, v in candidate.attrs.items())
        print(f'  {base_name} + {mutator_name}: {candidate.price / 1000000:.1f}M')  # ruff:ignore[print]
        print(f'    {attrs}')  # ruff:ignore[print]


def print_attrs(*, api_item: Item) -> None:
    item_id_item_name_map = {}
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'types.json').open() as f:
        for entry in json.load(f).values():
            item_id_item_name_map[entry['typeID']] = entry['typeName']
    attr_id_attr_name_map = {}
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'dogmaattributes.json').open() as f:
        for entry in json.load(f).values():
            attr_id_attr_name_map[entry['attributeID']] = entry['name']
    print('---')  # ruff:ignore[print]
    print(f'{item_id_item_name_map[api_item.type_id]}:')  # ruff:ignore[print]
    for attr_id in sorted(api_item.attrs, key=lambda i: attr_id_attr_name_map[i]):
        attr_name = attr_id_attr_name_map[attr_id]
        attr_val = api_item.attrs[attr_id].modified
        print(f'  {attr_name}: {attr_val}')  # ruff:ignore[print]


def print_attr_diff(*, attrs1: dict, attrs2: dict) -> None:
    item_id_item_name_map = {}
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'types.json').open() as f:
        for entry in json.load(f).values():
            item_id_item_name_map[entry['typeID']] = entry['typeName']
    attr_id_attr_name_map = {}
    with (PHOBOS_BASE_PATH / 'fsd_built' / 'dogmaattributes.json').open() as f:
        for entry in json.load(f).values():
            attr_id_attr_name_map[entry['attributeID']] = entry['name']
    print('---')  # ruff:ignore[print]
    attr_ids = set(attrs1.keys()) | set(attrs2.keys())
    for attr_id in sorted(attr_ids, key=lambda i: attr_id_attr_name_map[i]):
        try:
            attr1_val = attrs1[attr_id].modified
        except KeyError:
            attr1_val = None
        try:
            attr2_val = attrs2[attr_id].modified
        except KeyError:
            attr2_val = None
        if attr1_val != attr2_val:
            attr_name = attr_id_attr_name_map[attr_id]
            print(f'  {attr_name}: {attr1_val} -> {attr2_val}')  # ruff:ignore[print]
