import dataclasses
import typing

from fw.util import Absent, dc_to_dict

if typing.TYPE_CHECKING:
    from .opt_align_time import StatsOptionAlignTime
    from .opt_cap import StatsOptionCapDelta, StatsOptionCapSim
    from .opt_dmg import StatsOptionItemDmg
    from .opt_ehp import StatsOptionEhp
    from .opt_incoming_jam import StatsOptionInJam
    from .opt_jump import StatsOptionJump
    from .opt_mass import StatsOptionMass
    from .opt_mining import StatsOptionItemMining
    from .opt_outgoing_cps import StatsOptionItemOutCps
    from .opt_outgoing_nps import StatsOptionItemOutNps
    from .opt_outgoing_rps import StatsOptionItemOutRps
    from .opt_rounding import StatsOptionRounding
    from .opt_rps import StatsOptionErps, StatsOptionRps


@dataclasses.dataclass(kw_only=True)
class ItemStatsOptions:

    default: bool | type[Absent] = False
    # Output
    dmg: bool | list[StatsOptionItemDmg] | type[Absent] = Absent
    mps: bool | list[StatsOptionItemMining] | type[Absent] = Absent
    outgoing_nps: bool | list[StatsOptionItemOutNps] | type[Absent] = Absent
    outgoing_rps: bool | list[StatsOptionItemOutRps] | type[Absent] = Absent
    outgoing_cps: bool | list[StatsOptionItemOutCps] | type[Absent] = Absent
    # Resources
    cpu_use: bool | list[StatsOptionRounding] | type[Absent] = Absent
    powergrid_use: bool | list[StatsOptionRounding] | type[Absent] = Absent
    calibration_use: bool | type[Absent] = Absent
    drone_bay_use: bool | type[Absent] = Absent
    drone_bandwidth_use: bool | type[Absent] = Absent
    fighter_bay_use: bool | type[Absent] = Absent
    # Tank
    resists: bool | type[Absent] = Absent
    hp: bool | type[Absent] = Absent
    ehp: bool | list[StatsOptionEhp] | type[Absent] = Absent
    wc_ehp: bool | type[Absent] = Absent
    rps: bool | list[StatsOptionRps] | type[Absent] = Absent
    erps: bool | list[StatsOptionErps] | type[Absent] = Absent
    breach_resist: bool | type[Absent] = Absent
    # Cap
    cap_amount: bool | type[Absent] = Absent
    cap_delta: bool | list[StatsOptionCapDelta] | type[Absent] = Absent
    cap_sim: bool | list[StatsOptionCapSim] | type[Absent] = Absent
    neut_resist: bool | type[Absent] = Absent
    # Sensors
    locks: bool | type[Absent] = Absent
    lock_range: bool | type[Absent] = Absent
    scan_res: bool | type[Absent] = Absent
    sensors: bool | type[Absent] = Absent
    dscan_range: bool | type[Absent] = Absent
    probing_size: bool | type[Absent] = Absent
    incoming_jam: bool | list[StatsOptionInJam] | type[Absent] = Absent
    # Mobility
    speed: bool | type[Absent] = Absent
    align_time: bool | list[StatsOptionAlignTime] | type[Absent] = Absent
    sig_radius: bool | type[Absent] = Absent
    mass: bool | list[StatsOptionMass] | type[Absent] = Absent
    warp_speed: bool | type[Absent] = Absent
    max_warp_range: bool | type[Absent] = Absent
    jump: bool | list[StatsOptionJump] | type[Absent] = Absent
    # Misc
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
