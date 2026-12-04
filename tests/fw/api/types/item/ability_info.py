import dataclasses
import typing

from fw.api.types.helpers import effect_http_to_fw


@dataclasses.dataclass
class AbilityInfo:

    effect_id: int | str
    state: bool
    charge_count: int | None

    def __init__(self, *, data: list | tuple) -> None:
        effect_id, self.state, self.charge_count = data
        self.effect_id = effect_http_to_fw(effect_id=effect_id)

    def __getitem__(self, item: int) -> typing.Any:
        field = dataclasses.fields(self)[item]
        return getattr(self, field.name)

    def __eq__(self, other: list | tuple) -> bool:
        if isinstance(other, tuple):
            other = list(other)
        return [self.effect_id, self.state, self.charge_count] == other
