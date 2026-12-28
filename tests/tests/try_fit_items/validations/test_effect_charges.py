from fw.api import ValOptions


def test_state(client, consts):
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
    # Verification - modules are tried without charges, so it matters if they are tried as active
    assert api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(effect_charges=True)) == {eve_module_id: 1}
    assert api_fit.try_fit_items(
        type_ids=[eve_module_id],
        val_options=ValOptions(effect_charges=True),
        state_add_module_max=consts.ApiModuleState.active) == {}


def test_charge(client, consts):
    eve_grp_id = client.mk_eve_charge_group()
    eve_capacity_attr_id = client.mk_eve_attr(id_=consts.EveAttr.capacity)
    eve_volume_attr_id = client.mk_eve_attr(id_=consts.EveAttr.volume)
    eve_group_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_group1)
    eve_rate_attr_id = client.mk_eve_attr(id_=consts.EveAttr.charge_rate)
    eve_cycle_time_attr_id = client.mk_eve_attr()
    eve_effect_id = client.mk_eve_effect(
        id_=consts.UtilEffect.cycle_charge_rate,
        cat_id=consts.EveEffCat.target,
        duration_attr_id=eve_cycle_time_attr_id)
    eve_module_id = client.mk_eve_module(
        attrs={
            eve_group_attr_id: eve_grp_id,
            eve_capacity_attr_id: 1,
            eve_rate_attr_id: 4,
            eve_cycle_time_attr_id: 10000},
        eff_ids=[eve_effect_id],
        defeff_id=eve_effect_id)
    eve_charge1_id = client.mk_eve_charge(grp_id=eve_grp_id, attrs={eve_volume_attr_id: 0.3})
    eve_charge2_id = client.mk_eve_charge(grp_id=eve_grp_id, attrs={eve_volume_attr_id: 0.25})
    eve_implant_id = client.mk_eve_implant()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_module = api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification - only charge which is enough for a cycle fixes the module
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_charges=True),
        passing=[eve_charge2_id],
        failing=[eve_charge1_id, eve_implant_id])
    # Action
    api_module.change_module(charge_type_id=eve_charge2_id)
    # Verification - loaded charge is replaced by the tried one, and is put back after that
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_charges=True),
        passing=[eve_charge2_id, eve_implant_id],
        failing=[eve_charge1_id])
    api_val = api_fit.validate(options=ValOptions(effect_charges=True))
    assert api_val.passed is True


def test_ignore_current_fails(client, consts):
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
    eve_implant_id = client.mk_eve_implant()
    client.create_sources()
    api_sol = client.create_sol()
    api_fit = api_sol.create_fit()
    api_fit.add_module(type_id=eve_module_id, state=consts.ApiModuleState.active)
    # Verification
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_charges=True),
        passing=[],
        failing=[eve_implant_id])
    api_fit.check_try_fit_items(
        val_options=ValOptions(effect_charges=True),
        ignore_current_fails=True,
        passing=[eve_implant_id],
        failing=[])
