import dataclasses
import typing

from fw.util import Absent, dc_to_dict

if typing.TYPE_CHECKING:
    from .option import (
        StatsOptionFitDmg,
        StatsOptionFitMining,
        StatsOptionFitOutCps,
        StatsOptionFitOutNps,
        StatsOptionFitOutRps,
        StatsOptionMass,
    )


@dataclasses.dataclass(kw_only=True)
class FleetStatsOptions:

    default: bool | type[Absent] = False
    dmg: bool | list[StatsOptionFitDmg] | type[Absent] = Absent
    mps: bool | list[StatsOptionFitMining] | type[Absent] = Absent
    outgoing_nps: bool | list[StatsOptionFitOutNps] | type[Absent] = Absent
    outgoing_rps: bool | list[StatsOptionFitOutRps] | type[Absent] = Absent
    outgoing_cps: bool | list[StatsOptionFitOutCps] | type[Absent] = Absent
    mass: bool | list[StatsOptionMass] | type[Absent] = Absent

    def to_dict(self) -> dict:
        return dc_to_dict(data=self)
