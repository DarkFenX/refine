import typing
from dataclasses import dataclass

from fw import Absent
from fw.util import conditional_insert
from tests.stats.dmg import make_eve_charge_normal, make_eve_turret_proj, setup_dmg_basics

if typing.TYPE_CHECKING:
    from fw.api.types.fit import Fit
    from fw.api.types.item import Item
    from fw.client import TestClient
    from fw.consts import EveModOp, Rack
    from tests.stats.dmg.support import DmgBasicInfo


@dataclass(kw_only=True)
class OptDmgBasicInfo:
    dmg_basic_info: DmgBasicInfo
    low_slots_attr_id: int
    cpu_attr_id: int
    cpu_output_attr_id: int
    rig_slots_attr_id: int
    calibration_output_attr_id: int
    calibration_use_attr_id: int
    bonus_attr_id: int
    # Turret with 100 EM DPS in burst mode without crits, 101.505 with them
    turret_id: int
    charge_id: int

    def add_turret(
            self, *,
            api_fit: Fit,
            consts,  # ruff:ignore[missing-type-function-argument]
    ) -> Item:
        return api_fit.add_module(
            type_id=self.turret_id,
            state=consts.ApiModuleState.active,
            charge_type_id=self.charge_id)


def setup_opt_dmg_basics(
        *,
        client: TestClient,
        consts,  # ruff:ignore[missing-type-function-argument]
) -> OptDmgBasicInfo:
    dmg_basic_info = setup_dmg_basics(client=client, consts=consts)
    low_slots_attr_id = client.mk_eve_attr(id_=consts.EveAttr.low_slots)
    cpu_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu)
    cpu_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.cpu_output)
    rig_slots_attr_id = client.mk_eve_attr(id_=consts.EveAttr.upgrade_slots_left)
    calibration_output_attr_id = client.mk_eve_attr(id_=consts.EveAttr.upgrade_capacity)
    calibration_use_attr_id = client.mk_eve_attr(id_=consts.EveAttr.upgrade_cost)
    bonus_attr_id = client.mk_eve_attr()
    turret_id = make_eve_turret_proj(
        client=client, basic_info=dmg_basic_info, dmg_mult=1, cycle_time=1000, capacity=1, reload_time=10000)
    charge_id = make_eve_charge_normal(
        client=client, basic_info=dmg_basic_info, dmgs=(100, 0, 0, 0), volume=0.01)
    return OptDmgBasicInfo(
        dmg_basic_info=dmg_basic_info,
        low_slots_attr_id=low_slots_attr_id,
        cpu_attr_id=cpu_attr_id,
        cpu_output_attr_id=cpu_output_attr_id,
        rig_slots_attr_id=rig_slots_attr_id,
        calibration_output_attr_id=calibration_output_attr_id,
        calibration_use_attr_id=calibration_use_attr_id,
        bonus_attr_id=bonus_attr_id,
        turret_id=turret_id,
        charge_id=charge_id)


def make_eve_dmg_mod(
        *,
        client: TestClient,
        basic_info: OptDmgBasicInfo,
        consts,  # ruff:ignore[missing-type-function-argument]
        bonus: float,
        cpu: float | type[Absent] = Absent,
        rack: Rack | type[Absent] = Absent,
        op: EveModOp | type[Absent] = Absent,
        attrs: dict[int, float] | type[Absent] = Absent,
) -> int:
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul if op is Absent else op,
        affector_attr_id=basic_info.bonus_attr_id,
        affectee_attr_id=basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    mod_attrs = {basic_info.bonus_attr_id: bonus}
    conditional_insert(container=mod_attrs, path=[basic_info.cpu_attr_id], value=cpu)
    if attrs is not Absent:
        mod_attrs.update(attrs)
    return client.mk_eve_module(
        attrs=mod_attrs,
        eff_ids=[eve_effect_id],
        rack=consts.Rack.low if rack is Absent else rack)


def make_eve_dmg_mod_mutable(
        *,
        client: TestClient,
        basic_info: OptDmgBasicInfo,
        consts,  # ruff:ignore[missing-type-function-argument]
        bonus: float,
        bonus_range: tuple[float, float],
        cpu: float | type[Absent] = Absent,
        cpu_range: tuple[float, float] | type[Absent] = Absent,
        base_count: int = 1,
        mutator_count: int = 1,
) -> tuple[list[int], list[int]]:
    # Base types, and mutators which turn any of them into one mutated type
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=basic_info.bonus_attr_id,
        affectee_attr_id=basic_info.dmg_basic_info.dmg_mult_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    attrs = {basic_info.bonus_attr_id: bonus}
    conditional_insert(container=attrs, path=[basic_info.cpu_attr_id], value=cpu)
    eve_base_ids = [
        client.mk_eve_module(attrs=attrs, eff_ids=[eve_effect_id], rack=consts.Rack.low)
        for _ in range(base_count)]
    eve_mutated_id = client.mk_eve_module(is_dynamic=True, eff_ids=[eve_effect_id], rack=consts.Rack.low)
    mutator_attrs = {basic_info.bonus_attr_id: bonus_range}
    conditional_insert(container=mutator_attrs, path=[basic_info.cpu_attr_id], value=cpu_range)
    eve_mutator_ids = [
        client.mk_eve_mutator(items=[(eve_base_ids, eve_mutated_id)], attrs=mutator_attrs)
        for _ in range(mutator_count)]
    return eve_base_ids, eve_mutator_ids


def make_eve_dmg_rig(
        *,
        client: TestClient,
        basic_info: OptDmgBasicInfo,
        consts,  # ruff:ignore[missing-type-function-argument]
        bonus: float,
        calibration: float = 0,
        cpu_mult: float | type[Absent] = Absent,
) -> int:
    # Penalized together with damage modules; can change CPU output of a ship
    eve_mods = [client.mk_eve_effect_mod(
        func=consts.EveModFunc.loc,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.post_mul,
        affector_attr_id=basic_info.bonus_attr_id,
        affectee_attr_id=basic_info.dmg_basic_info.dmg_mult_attr_id)]
    attrs = {basic_info.bonus_attr_id: bonus, basic_info.calibration_use_attr_id: calibration}
    if cpu_mult is not Absent:
        eve_cpu_mult_attr_id = client.mk_eve_attr()
        attrs[eve_cpu_mult_attr_id] = cpu_mult
        eve_mods.append(client.mk_eve_effect_mod(
            func=consts.EveModFunc.item,
            loc=consts.EveModLoc.ship,
            op=consts.EveModOp.post_mul,
            affector_attr_id=eve_cpu_mult_attr_id,
            affectee_attr_id=basic_info.cpu_output_attr_id))
    eve_effect_id = client.mk_eve_effect(mod_info=eve_mods)
    return client.mk_eve_rig(attrs=attrs, eff_ids=[eve_effect_id])


def make_eve_cpu_item(
        *,
        client: TestClient,
        basic_info: OptDmgBasicInfo,
        consts,  # ruff:ignore[missing-type-function-argument]
        cpu_output: float,
        is_rig: bool = False,
) -> int:
    # Adds to CPU output of a ship
    eve_cpu_attr_id = client.mk_eve_attr()
    eve_mod = client.mk_eve_effect_mod(
        func=consts.EveModFunc.item,
        loc=consts.EveModLoc.ship,
        op=consts.EveModOp.mod_add,
        affector_attr_id=eve_cpu_attr_id,
        affectee_attr_id=basic_info.cpu_output_attr_id)
    eve_effect_id = client.mk_eve_effect(mod_info=[eve_mod])
    if is_rig:
        return client.mk_eve_rig(attrs={eve_cpu_attr_id: cpu_output}, eff_ids=[eve_effect_id])
    return client.mk_eve_module(attrs={eve_cpu_attr_id: cpu_output}, eff_ids=[eve_effect_id], rack=consts.Rack.low)


def make_eve_ship(
        *,
        client: TestClient,
        basic_info: OptDmgBasicInfo,
        low_slots: float,
        cpu_output: float | type[Absent] = Absent,
        rig_slots: float | type[Absent] = Absent,
        calibration: float | type[Absent] = Absent,
        attrs: dict[int, float] | type[Absent] = Absent,
) -> int:
    ship_attrs = {basic_info.low_slots_attr_id: low_slots}
    conditional_insert(container=ship_attrs, path=[basic_info.cpu_output_attr_id], value=cpu_output)
    conditional_insert(container=ship_attrs, path=[basic_info.rig_slots_attr_id], value=rig_slots)
    conditional_insert(container=ship_attrs, path=[basic_info.calibration_output_attr_id], value=calibration)
    if attrs is not Absent:
        ship_attrs.update(attrs)
    return client.mk_eve_ship(attrs=ship_attrs)
