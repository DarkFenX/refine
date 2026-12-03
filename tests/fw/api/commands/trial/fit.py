import dataclasses
import typing

from fw.api.commands import BaseCommand
from fw.api.commands.helpers import process_val_options_request
from fw.util import conditional_insert

if typing.TYPE_CHECKING:
    from fw.api.types import ValOptions
    from fw.consts import ApiMinionState, ApiModuleState
    from fw.util import Absent


@dataclasses.dataclass(kw_only=True)
class BaseTryItemsFitCmd(BaseCommand):

    type_ids: list[int]
    val_options: ValOptions | type[Absent]
    ignore_current_fails: bool | type[Absent]
    max_count: int | type[Absent]
    state_add_module_max: ApiModuleState | type[Absent]
    state_add_drone: ApiMinionState | type[Absent]
    state_add_fighter: ApiMinionState | type[Absent]
    state_change_drone: ApiMinionState | type[Absent]
    state_change_fighter: ApiMinionState | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'fit_try_items'
        body['type_ids'] = self.type_ids
        conditional_insert(
            container=body,
            path=['val_options'],
            value=process_val_options_request(options=self.val_options))
        conditional_insert(container=body, path=['ignore_current_fails'], value=self.ignore_current_fails)
        conditional_insert(container=body, path=['max_count'], value=self.max_count)
        conditional_insert(container=body, path=['state_add_module_max'], value=self.state_add_module_max)
        conditional_insert(container=body, path=['state_add_drone'], value=self.state_add_drone)
        conditional_insert(container=body, path=['state_add_fighter'], value=self.state_add_fighter)
        conditional_insert(container=body, path=['state_change_drone'], value=self.state_change_drone)
        conditional_insert(container=body, path=['state_change_fighter'], value=self.state_change_fighter)
        return body


@dataclasses.dataclass(kw_only=True)
class FitTryItemsFitCmd(BaseTryItemsFitCmd):
    ...


@dataclasses.dataclass(kw_only=True)
class SolTryItemsFitCmd(BaseTryItemsFitCmd):

    fit_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['fit_id'] = self.fit_id
        return body
