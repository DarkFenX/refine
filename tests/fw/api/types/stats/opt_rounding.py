import dataclasses
import typing

from fw.util import Absent

if typing.TYPE_CHECKING:
    from fw.consts import ApiStatRounding


@dataclasses.dataclass(kw_only=True)
class StatsOptionRounding:

    rounding: ApiStatRounding | type[Absent] = Absent
