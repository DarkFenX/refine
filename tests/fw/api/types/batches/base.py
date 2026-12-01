import dataclasses
import enum
import typing

from fw.api.types.helpers import try_items_http_to_fw
from fw.api.types.item import Item

if typing.TYPE_CHECKING:
    from fw.aliases import JsonPredicate, ReqHook
    from fw.api import ApiClient
    from fw.api.commands import BaseCommand
    from fw.api.types.fit import Fit
    from fw.request import Request
    from fw.response import Response


@enum.unique
class DataFillKind(enum.StrEnum):
    copy_map = 'copy_map'
    try_items = 'try_items'
    id_regular = 'id_regular'
    id_charge = 'id_charge'


@dataclasses.dataclass(kw_only=True)
class EntityData:
    kind: DataFillKind
    data: dict


class BaseCmdBatchCtx:

    def __init__(
            self, *,
            client: ApiClient,
            sol_id: str,
            hook_req: ReqHook | None,
            status_code: int,
            json_predicate: JsonPredicate,
    ) -> None:
        self._client = client
        self._sol_id = sol_id
        self._hook_req = hook_req
        self._status_code = status_code
        self._json_predicate = json_predicate
        self._commands: list[BaseCommand] = []
        self._ret_datas: dict[int, EntityData] = {}

    # Entity making methods are supposed to be called after command has been added
    def _make_item(self) -> Item:
        index = len(self._commands) - 1
        data = {'id': f'#{index}', 'charge': {'id': f'#{index}c'}}
        self._ret_datas[index] = EntityData(kind=DataFillKind.id_regular, data=data)
        return Item(client=self._client, data=data, sol_id=self._sol_id)

    def _make_item_charge(self) -> Item:
        index = len(self._commands) - 1
        data = {'id': f'#{index}c'}
        self._ret_datas[index] = EntityData(kind=DataFillKind.id_charge, data=data)
        return Item(client=self._client, data=data, sol_id=self._sol_id)

    def _make_fit_info(self) -> Fit:
        from fw.api.types.fit import Fit  # ruff:ignore[import-outside-top-level]
        index = len(self._commands) - 1
        data = {}
        self._ret_datas[index] = EntityData(kind=DataFillKind.copy_map, data=data)
        return Fit(client=self._client, data=data, sol_id=self._sol_id)

    def _make_item_info(self) -> Item:
        index = len(self._commands) - 1
        data = {}
        self._ret_datas[index] = EntityData(kind=DataFillKind.copy_map, data=data)
        return Item(client=self._client, data=data, sol_id=self._sol_id)

    def _make_stats[T](self, *, cls: type[T]) -> T:
        index = len(self._commands) - 1
        data = {}
        self._ret_datas[index] = EntityData(kind=DataFillKind.copy_map, data=data)
        return cls(data=data)

    def _make_try_items(self) -> dict[int, int]:
        index = len(self._commands) - 1
        data = {}
        self._ret_datas[index] = EntityData(kind=DataFillKind.try_items, data=data)
        return data

    def _make_val_result[T](self, *, cls: type[T]) -> T:
        index = len(self._commands) - 1
        data = {}
        self._ret_datas[index] = EntityData(kind=DataFillKind.copy_map, data=data)
        return cls(data=data)

    def _clear_ret_datas(self) -> None:
        for entity_data in self._ret_datas.values():
            entity_data.data.clear()

    def _process_request(self, *, req: Request) -> Response:
        if self._hook_req is not None:
            self._hook_req(req)
        resp = req.send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=self._status_code, json_predicate=self._json_predicate)
        return resp

    def _fill_entity_data(self, *, resp_data: list) -> None:
        # Update IDs in all the entities which were created by the commands
        for i, cmd_result in enumerate(resp_data):
            if i not in self._ret_datas:
                continue
            entity_data = self._ret_datas[i]
            match entity_data.kind:
                case DataFillKind.copy_map:
                    self.__copy_entity_map(entity_data=entity_data, cmd_result=cmd_result)
                case DataFillKind.try_items:
                    self.__copy_try_items(entity_data=entity_data, cmd_result=cmd_result)
                case DataFillKind.id_regular:
                    self.__fill_entity_ids_regular(entity_data=entity_data, cmd_result=cmd_result)
                case DataFillKind.id_charge:
                    self.__fill_entity_ids_charge(entity_data=entity_data, cmd_result=cmd_result)

    @staticmethod
    def __copy_entity_map(*, entity_data: EntityData, cmd_result: dict) -> None:
        entity_data.data.clear()
        entity_data.data.update(cmd_result)

    @staticmethod
    def __copy_try_items(*, entity_data: EntityData, cmd_result: dict) -> None:
        entity_data.data.clear()
        entity_data.data.update(try_items_http_to_fw(data=cmd_result))

    @staticmethod
    def __fill_entity_ids_regular(*, entity_data: EntityData, cmd_result: dict) -> None:
        if 'fleet_id' in cmd_result:
            entity_data.data['id'] = cmd_result['fleet_id']
        if 'fit_id' in cmd_result:
            entity_data.data['id'] = cmd_result['fit_id']
        if 'item_id' in cmd_result:
            entity_data.data['id'] = cmd_result['item_id']
        if 'charge_item_id' in cmd_result:
            entity_data.data['charge'] = {'id': cmd_result['charge_item_id']}

    @staticmethod
    def __fill_entity_ids_charge(*, entity_data: EntityData, cmd_result: dict) -> None:
        if 'charge_item_id' in cmd_result:
            entity_data.data['id'] = cmd_result['charge_item_id']
