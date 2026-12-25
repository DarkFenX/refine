import dataclasses
import typing


@dataclasses.dataclass
class ValUnusableSlotIssue:

    max: int | None
    users: list[str]

    def __init__(self, *, data: list | tuple) -> None:
        self.max, users = data
        self.users = sorted(users)

    def __getitem__(self, item: int) -> typing.Any:
        field = dataclasses.fields(self)[item]
        return getattr(self, field.name)

    def __eq__(self, other: list | tuple) -> bool:
        if isinstance(other, tuple):
            other = list(other)
        return [self.max, self.users] == other
