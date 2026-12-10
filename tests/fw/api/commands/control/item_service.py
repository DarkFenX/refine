import dataclasses
import typing

from fw.api.commands import BaseCommand
from fw.api.commands.helpers import process_effect_map_request, process_pos_mode_request
from fw.util import conditional_insert

if typing.TYPE_CHECKING:
    from fw.api.types import AddMode, MoveMode
    from fw.consts import ApiEffMode, ApiServiceState
    from fw.util import Absent


@dataclasses.dataclass(kw_only=True)
class BaseCtlServiceCmd(BaseCommand):

    type_id: int | type[Absent]
    state: ApiServiceState | type[Absent]
    effect_modes: dict[int | str, ApiEffMode] | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        conditional_insert(container=body, path=['type_id'], value=self.type_id)
        conditional_insert(container=body, path=['state'], value=self.state)
        conditional_insert(
            container=body,
            path=['effect_modes'],
            value=process_effect_map_request(effect_map=self.effect_modes))
        return body


####################################################################################################
# Addition
####################################################################################################
@dataclasses.dataclass(kw_only=True)
class BaseCtlServiceAddCmd(BaseCtlServiceCmd):

    add_mode: AddMode | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        conditional_insert(container=body, path=['add_mode'], value=process_pos_mode_request(mode=self.add_mode))
        return body


@dataclasses.dataclass(kw_only=True)
class ItemCtlServiceAddCmd(BaseCtlServiceAddCmd):

    fit_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service'
        body['fit_id'] = self.fit_id
        return body


@dataclasses.dataclass(kw_only=True)
class FitCtlServiceAddCmd(BaseCtlServiceAddCmd):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service_add'
        return body


@dataclasses.dataclass(kw_only=True)
class SolCtlServiceAddCmd(BaseCtlServiceAddCmd):

    fit_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service_add'
        body['fit_id'] = self.fit_id
        return body


####################################################################################################
# Changing
####################################################################################################
@dataclasses.dataclass(kw_only=True)
class BaseCtlServiceChangeCmd(BaseCtlServiceCmd):

    move: MoveMode | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        conditional_insert(container=body, path=['move'], value=process_pos_mode_request(mode=self.move))
        return body


@dataclasses.dataclass(kw_only=True)
class ItemCtlServiceChangeCmd(BaseCtlServiceChangeCmd):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service'
        return body


@dataclasses.dataclass(kw_only=True)
class FitCtlServiceChangeCmd(BaseCtlServiceChangeCmd):

    item_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service_change'
        body['item_id'] = self.item_id
        return body


@dataclasses.dataclass(kw_only=True)
class SolCtlServiceChangeCmd(BaseCtlServiceChangeCmd):

    item_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'service_change'
        body['item_id'] = self.item_id
        return body
