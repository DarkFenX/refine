import dataclasses

from fw.util import Absent, dc_to_dict

type ValOption = bool | list[int | str] | type[Absent]


@dataclasses.dataclass(kw_only=True)
class ValOptions:

    default: bool | type[Absent] = False
    # Generic
    not_loaded_item: ValOption = Absent
    item_kind: ValOption = Absent
    skill_reqs: ValOption = Absent
    effect_charges: ValOption = Absent
    effect_duration: ValOption = Absent
    # Implants/boosters
    implant_slot_index: ValOption = Absent
    booster_slot_index: ValOption = Absent
    # Shared between mod-alike items
    cpu_optimistic: ValOption = Absent
    cpu_pessimistic: ValOption = Absent
    powergrid_optimistic: ValOption = Absent
    powergrid_pessimistic: ValOption = Absent
    ship_limit: ValOption = Absent
    max_group_fitted: ValOption = Absent
    max_group_online: ValOption = Absent
    max_group_active: ValOption = Absent
    max_type_fitted: ValOption = Absent
    item_vs_ship_kind: ValOption = Absent
    # Modules
    high_slot_count: ValOption = Absent
    mid_slot_count: ValOption = Absent
    low_slot_count: ValOption = Absent
    turret_slot_count: ValOption = Absent
    launcher_slot_count: ValOption = Absent
    module_state: ValOption = Absent
    capital_module: ValOption = Absent
    overload_skill: ValOption = Absent
    unusable_cap: ValOption = Absent
    # Charges
    charge_group: ValOption = Absent
    charge_size: ValOption = Absent
    charge_volume: ValOption = Absent
    # Rigs
    rig_slot_count: ValOption = Absent
    calibration: ValOption = Absent
    rig_size: ValOption = Absent
    # Services
    service_slot_count: ValOption = Absent
    # T3 subsystems/stances
    subsystem_slot_count: ValOption = Absent
    subsystem_slot_index: ValOption = Absent
    ship_stance: ValOption = Absent
    # Drones
    drone_bay: ValOption = Absent
    launched_drone_count: ValOption = Absent
    drone_bandwidth_current: ValOption = Absent
    drone_bandwidth_potential: ValOption = Absent
    unlaunchable_drone_slot: ValOption = Absent
    unlaunchable_drone_bandwidth: ValOption = Absent
    drone_group: ValOption = Absent
    # Fighters
    fighter_bay_all: ValOption = Absent
    fighter_bay_inbay: ValOption = Absent
    launched_fighter_count: ValOption = Absent
    launched_heavy_fighter_count: ValOption = Absent
    launched_light_fighter_count: ValOption = Absent
    launched_support_fighter_count: ValOption = Absent
    launched_st_heavy_fighter_count: ValOption = Absent
    launched_st_light_fighter_count: ValOption = Absent
    launched_st_support_fighter_count: ValOption = Absent
    unlaunchable_fighter: ValOption = Absent
    unlaunchable_heavy_fighter: ValOption = Absent
    unlaunchable_light_fighter: ValOption = Absent
    unlaunchable_support_fighter: ValOption = Absent
    unlaunchable_st_heavy_fighter: ValOption = Absent
    unlaunchable_st_light_fighter: ValOption = Absent
    unlaunchable_st_support_fighter: ValOption = Absent
    fighter_squad_size: ValOption = Absent
    # Projection, destination side
    activation_blocked: ValOption = Absent
    effect_stopper: ValOption = Absent
    cloaking_blocked: ValOption = Absent
    # Projection, source side
    projectee_filter: ValOption = Absent
    assist_immunity: ValOption = Absent
    offense_immunity: ValOption = Absent
    resist_immunity: ValOption = Absent
    # Sec zone
    sec_zone_fitted: ValOption = Absent
    sec_zone_online: ValOption = Absent
    sec_zone_active: ValOption = Absent
    sec_zone_unonlineable: ValOption = Absent
    sec_zone_unactivable: ValOption = Absent
    sec_zone_effect: ValOption = Absent

    def to_dict(self) -> dict:
        return dc_to_dict(data=self)
