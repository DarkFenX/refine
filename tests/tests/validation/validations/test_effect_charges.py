from fw import check_no_field
from fw.api import ValOptions


def test_charge_rate(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_rate_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_rate)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    # Module can take 3 bigger charges, or 4 smaller ones, which is just enough for a cycle
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_rate_attr_id: 4, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge1_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 0.3})
    eve_charge2_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 0.25})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(charge_type_id=eve_charge1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(charge_type_id=eve_charge2_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(charge_type_id=eve_charge1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(charge_type_id=eve_charge2_id)
    api_module.change_module(charge_type_id=None)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.remove()
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_crystal(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_crystal,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge1_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1.2, eve_hp_attr_id: 1})
    eve_charge2_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1, eve_hp_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(charge_type_id=eve_charge1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(charge_type_id=eve_charge2_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(charge_type_id=None)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}


def test_crystal_hp(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_dmg_flag_attr_id = client.mk_eve_attr(id_=consts.EveAttr.crystals_get_damaged)
    eve_hp_attr_id = client.mk_eve_attr(id_=consts.EveAttr.hp)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_laser_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.tgt_attack,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_miner_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.mining_laser,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_laser_id, eve_miner_id = (
        client.mk_eve_module(
            attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
            eff_ids=[eve_effect_id],
            defeff_id=eve_effect_id)
        for eve_effect_id in (eve_laser_effect_id, eve_miner_effect_id))
    eve_charge1_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1, eve_hp_attr_id: 1})
    eve_charge2_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1, eve_hp_attr_id: 0})
    eve_charge3_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1, eve_hp_attr_id: -1})
    eve_charge4_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1})
    eve_charge5_id = client.mk_eve_charge(
        attrs={eve_volume_attr_id: 1, eve_hp_attr_id: 0, eve_dmg_flag_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_laser = api_fit.add_module(
        type_id=eve_laser_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge1_id)
    api_miner = api_fit.add_module(
        type_id=eve_miner_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    for eve_charge_id in (eve_charge2_id, eve_charge3_id, eve_charge4_id, eve_charge5_id):
        # Action
        api_laser.change_module(charge_type_id=eve_charge_id)
        api_miner.change_module(charge_type_id=eve_charge_id)
        # Verification - crystals without HP cannot be used regardless of them being damaged by use or
        # not, but mining lasers do not need crystals
        api_val = api_fit.validate(options=ValOptions(effect_charges=True))
        assert api_val.passed is False
        assert api_val.details.effect_charges == {api_laser.id: [eve_laser_effect_id]}
    # Action
    api_laser.change_module(charge_type_id=eve_charge1_id)
    api_miner.change_module(charge_type_id=eve_charge1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_charges_not_needed(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_none_effect_id = client.mk_eve_effect(cat_id=consts.EveEffCat.active, duration_attr_id=eve_cycle_time_attr_id)
    eve_gun_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.tgt_attack,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_ancillary_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.fueled_armor_repair,
        cat_id=consts.EveEffCat.active,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_none_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_none_effect_id],
        defeff_id=eve_none_effect_id)
    eve_civilian_gun_id = client.mk_eve_module(
        attrs={eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_gun_effect_id],
        defeff_id=eve_gun_effect_id)
    eve_ancillary_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_ancillary_effect_id],
        defeff_id=eve_ancillary_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    for eve_module_id in (eve_none_id, eve_civilian_gun_id, eve_ancillary_id):
        api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification - ancillary modules can run without charges, civilian guns do not have capacity
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_fighter(client, consts):
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.EveEffect.ftr_abil_missiles,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_abil_id = client.mk_eve_abil(id_=consts.EveAbil.heavy_rocket_salvo)
    eve_fighter1_id, eve_fighter2_id, eve_fighter3_id = (
        client.mk_eve_fighter(
            attrs={eve_cycle_time_attr_id: 10000},
            eff_ids=[eve_effect_id],
            defeff_id=eve_effect_id,
            abils=[client.mk_eve_item_abil(id_=eve_abil_id, charge_count=charge_count, charge_rearm_time=4)])
        for charge_count in (0, 1, None))
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fighter1 = api_fit.add_fighter(type_id=eve_fighter1_id, state=consts.ApiMinionState.engaging)
    api_fit.add_fighter(type_id=eve_fighter2_id, state=consts.ApiMinionState.engaging)
    api_fit.add_fighter(type_id=eve_fighter3_id, state=consts.ApiMinionState.engaging)
    # Verification - ability without charge count has unlimited charges
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_fighter1.id: [eve_effect_id]}
    # Action
    api_fighter1.change_fighter(state=consts.ApiMinionState.in_space)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_state_effect_mode(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.online)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(effect_modes={eve_effect_id: consts.ApiEffMode.force_stop})
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(
        state=consts.ApiModuleState.offline,
        effect_modes={eve_effect_id: consts.ApiEffMode.force_run})
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}


def test_known_failures(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module1 = api_fit.add_module(
        type_id=eve_module_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    api_module2 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    api_module3 = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=[api_module2.id]))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module3.id: [eve_effect_id]}
    api_val = api_fit.validate(options=ValOptions(effect_charges=[api_module3.id]))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module2.id: [eve_effect_id]}
    api_val = api_fit.validate(options=ValOptions(effect_charges=[api_module1.id, api_module2.id, api_module3.id]))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_switch_type_id_module(client, consts):
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_rate_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_rate)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module1_id, eve_module2_id = (
        client.mk_eve_module(
            attrs={eve_capacity_attr_id: 1, eve_rate_attr_id: rate, eve_cycle_time_attr_id: 10000},
            eff_ids=[eve_effect_id],
            defeff_id=eve_effect_id)
        for rate in (4, 5))
    eve_module3_id = client.alloc_item_id()
    eve_charge_id = client.mk_eve_charge(attrs={eve_volume_attr_id: 0.25})
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(
        type_id=eve_module1_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_module2_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_module.change_module(type_id=eve_module3_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_module.change_module(type_id=eve_module1_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_switch_src(client, consts):
    # Charge is available just in one of sources
    eve_d1 = client.mk_eve_data()
    eve_d2 = client.mk_eve_data()
    eve_capacity_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2], id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2], id_=consts.EveAttr.volume)
    eve_cycle_time_attr_id = client.mk_eve_attr(datas=[eve_d1, eve_d2])
    eve_effect_id = client.mk_eve_effect(
        datas=[eve_d1, eve_d2],
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        datas=[eve_d1, eve_d2],
        attrs={eve_capacity_attr_id: 1, eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge_id = client.alloc_item_id(datas=[eve_d1, eve_d2])
    client.mk_eve_charge(datas=[eve_d1], id_=eve_charge_id, attrs={eve_volume_attr_id: 1})
    client.create_sources()
    api_sol = client.create_sol(data=eve_d1)
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(
        type_id=eve_module_id, state=consts.ApiModuleState.active, charge_type_id=eve_charge_id)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
    # Action
    api_sol.change_src(data=eve_d2)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is False
    assert api_val.details.effect_charges == {api_module.id: [eve_effect_id]}
    # Action
    api_sol.change_src(data=eve_d1)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]


def test_no_duration_attr(client, consts):
    # Effects which do not specify duration do not cycle, and need no charges for that
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_effect_id = client.mk_eve_effect(id_=consts.UtilEffect.cycle_charge_rate, cat_id=consts.EveEffCat.target)
    eve_module_id = client.mk_eve_module(
        attrs={eve_capacity_attr_id: 1},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True
    with check_no_field():
        api_val.details  # ruff:ignore[useless-expression]
