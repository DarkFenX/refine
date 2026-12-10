import dataclasses
import typing

from fw.api.commands import BaseCommand
from fw.api.commands.helpers import process_effect_map_request, process_pos_mode_request
from fw.util import conditional_insert

if typing.TYPE_CHECKING:
    from fw.api.types import AddMode, MoveMode
    from fw.consts import ApiEffMode
    from fw.util import Absent


@dataclasses.dataclass(kw_only=True)
class BaseCtlRigCmd(BaseCommand):

    type_id: int | type[Absent]
    state: bool | type[Absent]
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
class BaseCtlRigAddCmd(BaseCtlRigCmd):

    add_mode: AddMode | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        conditional_insert(container=body, path=['add_mode'], value=process_pos_mode_request(mode=self.add_mode))
        return body


@dataclasses.dataclass(kw_only=True)
class ItemCtlRigAddCmd(BaseCtlRigAddCmd):

    fit_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig'
        body['fit_id'] = self.fit_id
        return body


@dataclasses.dataclass(kw_only=True)
class FitCtlRigAddCmd(BaseCtlRigAddCmd):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig_add'
        return body


@dataclasses.dataclass(kw_only=True)
class SolCtlRigAddCmd(BaseCtlRigAddCmd):

    fit_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig_add'
        body['fit_id'] = self.fit_id
        return body


####################################################################################################
# Changing
####################################################################################################
@dataclasses.dataclass(kw_only=True)
class BaseCtlRigChangeCmd(BaseCtlRigCmd):

    move: MoveMode | type[Absent]

    def serialize(self) -> dict:
        body = super().serialize()
        conditional_insert(container=body, path=['move'], value=process_pos_mode_request(mode=self.move))
        return body


@dataclasses.dataclass(kw_only=True)
class ItemCtlRigChangeCmd(BaseCtlRigChangeCmd):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig'
        return body


@dataclasses.dataclass(kw_only=True)
class FitCtlRigChangeCmd(BaseCtlRigChangeCmd):

    item_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig_change'
        body['item_id'] = self.item_id
        return body


@dataclasses.dataclass(kw_only=True)
class SolCtlRigChangeCmd(BaseCtlRigChangeCmd):

    item_id: str

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rig_change'
        body['item_id'] = self.item_id
        return body
