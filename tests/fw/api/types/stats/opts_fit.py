import dataclasses
import typing

from fw.util import Absent, dc_to_dict

if typing.TYPE_CHECKING:
    from .opt_align_time import StatsOptionAlignTime
    from .opt_cap import StatsOptionCapDelta, StatsOptionCapSim
    from .opt_dmg import StatsOptionFitDmg
    from .opt_drone_bandwidth import StatsOptionDroneBandwidth
    from .opt_ehp import StatsOptionEhp
    from .opt_incoming_jam import StatsOptionInJam
    from .opt_jump import StatsOptionJump
    from .opt_mass import StatsOptionMass
    from .opt_mining import StatsOptionFitMining
    from .opt_outgoing_cps import StatsOptionFitOutCps
    from .opt_outgoing_nps import StatsOptionFitOutNps
    from .opt_outgoing_rps import StatsOptionFitOutRps
    from .opt_rounding import StatsOptionRounding
    from .opt_rps import StatsOptionErps, StatsOptionRps


@dataclasses.dataclass(kw_only=True)
class FitStatsOptions:

    default: bool | type[Absent] = False
    # Fit output stats
    dmg: bool | list[StatsOptionFitDmg] | type[Absent] = Absent
    mps: bool | list[StatsOptionFitMining] | type[Absent] = Absent
    outgoing_nps: bool | list[StatsOptionFitOutNps] | type[Absent] = Absent
    outgoing_rps: bool | list[StatsOptionFitOutRps] | type[Absent] = Absent
    outgoing_cps: bool | list[StatsOptionFitOutCps] | type[Absent] = Absent
    # Fit resources
    cpu: bool | list[StatsOptionRounding] | type[Absent] = Absent
    powergrid: bool | list[StatsOptionRounding] | type[Absent] = Absent
    calibration: bool | type[Absent] = Absent
    drone_bay: bool | type[Absent] = Absent
    drone_bandwidth: bool | list[StatsOptionDroneBandwidth] | type[Absent] = Absent
    fighter_bay: bool | type[Absent] = Absent
    # Fit slots
    high_slots: bool | type[Absent] = Absent
    mid_slots: bool | type[Absent] = Absent
    low_slots: bool | type[Absent] = Absent
    turret_slots: bool | type[Absent] = Absent
    launcher_slots: bool | type[Absent] = Absent
    rig_slots: bool | type[Absent] = Absent
    service_slots: bool | type[Absent] = Absent
    subsystem_slots: bool | type[Absent] = Absent
    launched_drones: bool | type[Absent] = Absent
    launched_fighters: bool | type[Absent] = Absent
    launched_heavy_fighters: bool | type[Absent] = Absent
    launched_light_fighters: bool | type[Absent] = Absent
    launched_support_fighters: bool | type[Absent] = Absent
    launched_st_heavy_fighters: bool | type[Absent] = Absent
    launched_st_light_fighters: bool | type[Absent] = Absent
    launched_st_support_fighters: bool | type[Absent] = Absent
    # Ship tank
    resists: bool | type[Absent] = Absent
    hp: bool | type[Absent] = Absent
    ehp: bool | list[StatsOptionEhp] | type[Absent] = Absent
    wc_ehp: bool | type[Absent] = Absent
    rps: bool | list[StatsOptionRps] | type[Absent] = Absent
    erps: bool | list[StatsOptionErps] | type[Absent] = Absent
    breach_resist: bool | type[Absent] = Absent
    # Ship cap
    cap_amount: bool | type[Absent] = Absent
    cap_delta: bool | list[StatsOptionCapDelta] | type[Absent] = Absent
    cap_sim: bool | list[StatsOptionCapSim] | type[Absent] = Absent
    neut_resist: bool | type[Absent] = Absent
    # Ship sensors
    locks: bool | type[Absent] = Absent
    lock_range: bool | type[Absent] = Absent
    scan_res: bool | type[Absent] = Absent
    sensors: bool | type[Absent] = Absent
    dscan_range: bool | type[Absent] = Absent
    probing_size: bool | type[Absent] = Absent
    incoming_jam: bool | list[StatsOptionInJam] | type[Absent] = Absent
    # Ship mobility
    speed: bool | type[Absent] = Absent
    align_time: bool | list[StatsOptionAlignTime] | type[Absent] = Absent
    sig_radius: bool | type[Absent] = Absent
    mass: bool | list[StatsOptionMass] | type[Absent] = Absent
    warp_speed: bool | type[Absent] = Absent
    max_warp_range: bool | type[Absent] = Absent
    jump: bool | list[StatsOptionJump] | type[Absent] = Absent
    # Ship misc stats
    drone_control_range: bool | type[Absent] = Absent
    can_warp: bool | type[Absent] = Absent
    can_jump_gate: bool | type[Absent] = Absent
    can_jump_wormhole: bool | type[Absent] = Absent
    can_jump_drive: bool | type[Absent] = Absent
    can_dock_station: bool | type[Absent] = Absent
    can_dock_citadel: bool | type[Absent] = Absent
    can_tether: bool | type[Absent] = Absent

    def to_dict(self) -> dict:
        return dc_to_dict(data=self)
