import typing

from fw import eve
from fw.api.commands import RootCtlSolCreateCmd
from fw.api.commands.helpers import process_stats_options_request
from fw.api.types import Sol, ValOptions
from fw.consts import ApiSolInfoMode
from fw.request import Request
from fw.util import Absent, Default, conditional_insert
from .base import ApiClientBase

if typing.TYPE_CHECKING:
    from fw.aliases import JsonPredicate
    from fw.api.aliases import DpsProfileAlias, StateChanges, StatsOptions
    from fw.api.commands import BaseCommand
    from fw.api.types import FitStatsOptions, FleetStatsOptions, ItemStatsOptions
    from fw.consts import (
        ApiFitInfoMode,
        ApiFleetInfoMode,
        ApiItemInfoMode,
        ApiModuleState,
        ApiNpcProp,
        ApiOptionalReload,
        ApiRearmMinion,
        ApiSecZone,
        ApiValResultMode,
    )


class ApiSolCheckError(Exception):
    ...


class ApiClientSol(ApiClientBase, eve.EveDataManager):

    def __init__(self, **kwargs) -> None:
        super().__init__(**kwargs)
        self.__created_sols: set[Sol] = set()

    def create_sol_request(
            self, *,
            data: eve.EveObjects | type[Absent | Default],
            sec_zone: ApiSecZone | type[Absent],
            default_incoming_dps: DpsProfileAlias | type[Absent],
            default_spool: str | type[Absent],
            default_npc_prop: ApiNpcProp | type[Absent],
            default_optional_reloads: ApiOptionalReload | type[Absent],
            default_rearm_minions: ApiRearmMinion | type[Absent],
            sol_info_mode: ApiSolInfoMode | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        # Body
        src_alias = Absent
        if data is not Absent:
            if data is Default:
                data = self._get_default_eve_data()
            src_alias = data.alias
        body = RootCtlSolCreateCmd(
            src_alias=src_alias,
            sec_zone=sec_zone,
            default_incoming_dps=default_incoming_dps,
            default_spool=default_spool,
            default_npc_prop=default_npc_prop,
            default_optional_reloads=default_optional_reloads,
            default_rearm_minions=default_rearm_minions).serialize()
        # Params
        params = {}
        conditional_insert(container=params, path=['sol'], value=sol_info_mode)
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        # Make request
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol',
            'params': params}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def create_sol(
            self, *,
            data: eve.EveObjects | type[Absent | Default] = Default,
            sec_zone: ApiSecZone | type[Absent] = Absent,
            default_incoming_dps: DpsProfileAlias | type[Absent] = Absent,
            default_spool: str | type[Absent] = Absent,
            default_npc_prop: ApiNpcProp | type[Absent] = Absent,
            default_optional_reloads: ApiOptionalReload | type[Absent] = Absent,
            default_rearm_minions: ApiRearmMinion | type[Absent] = Absent,
            sol_info_mode: ApiSolInfoMode | type[Absent] = ApiSolInfoMode.id,
            fleet_info_mode: ApiFleetInfoMode | type[Absent] = Absent,
            fit_info_mode: ApiFitInfoMode | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = Absent,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Sol | None:
        if data is Default:
            data = self._get_default_eve_data()
        resp = self.create_sol_request(
            data=data,
            sec_zone=sec_zone,
            default_incoming_dps=default_incoming_dps,
            default_spool=default_spool,
            default_npc_prop=default_npc_prop,
            default_optional_reloads=default_optional_reloads,
            default_rearm_minions=default_rearm_minions,
            sol_info_mode=sol_info_mode,
            fleet_info_mode=fleet_info_mode,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            sol = Sol(client=self, data=resp.json())
            self.__created_sols.add(sol)
            return sol
        return None

    @property
    def created_sols(self) -> set[Sol]:
        return self.__created_sols

    def get_sol(
            self, *,
            sol_id: str,
            sol_info_mode: ApiSolInfoMode | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Sol | None:
        resp = self.get_sol_request(
            sol_id=sol_id,
            sol_info_mode=sol_info_mode,
            fleet_info_mode=fleet_info_mode,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            return Sol(client=self, data=resp.json())
        return None

    def get_sol_request(
            self, *,
            sol_id: str,
            sol_info_mode: ApiSolInfoMode | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['sol'], value=sol_info_mode)
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='GET',
            url=f'{self._base_url}/sol/{sol_id}',
            params=params)

    def change_sol_src_request(
            self, *,
            sol_id: str,
            data: eve.EveObjects | type[Absent | Default],
            sol_info_mode: ApiSolInfoMode | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        body = {}
        if data is not Absent:
            if data is Default:
                data = self._get_default_eve_data()
            body['src_alias'] = data.alias
        params = {}
        conditional_insert(container=params, path=['sol'], value=sol_info_mode)
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='PATCH',
            url=f'{self._base_url}/sol/{sol_id}/src',
            params=params,
            json=body)

    def remove_sol_request(self, *, sol_id: str) -> Request:
        return Request(
            client=self,
            method='DELETE',
            url=f'{self._base_url}/sol/{sol_id}')

    def cleanup_sols(self) -> None:
        for sol in self.__created_sols.copy():
            sol.remove()

    def get_sol_stats_request(
            self, *,
            sol_id: str,
            fleet_options: StatsOptions[FleetStatsOptions] | type[Absent],
            fit_options: StatsOptions[FitStatsOptions] | type[Absent],
            item_options: StatsOptions[ItemStatsOptions] | type[Absent],
            state_change_module: StateChanges[ApiModuleState] | type[Absent],
    ) -> Request:
        body = {}
        conditional_insert(
            container=body,
            path=['fleet_options'],
            value=process_stats_options_request(options=fleet_options))
        conditional_insert(
            container=body,
            path=['fit_options'],
            value=process_stats_options_request(options=fit_options))
        conditional_insert(
            container=body,
            path=['item_options'],
            value=process_stats_options_request(options=item_options))
        conditional_insert(container=body, path=['state_change_module'], value=state_change_module)
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/stats'}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def validate_sol_request(
            self, *,
            sol_id: str,
            fit_ids: list[str] | type[Absent],
            options: ValOptions | type[Absent],
            val_result_mode: ApiValResultMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['validation'], value=val_result_mode)
        body = {}
        conditional_insert(container=body, path=['fit_ids'], value=fit_ids)
        conditional_insert(
            container=body,
            path=['options'],
            value=options.to_dict() if isinstance(options, ValOptions) else options)
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/validate',
            'params': params}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def sol_command_request(
            self, *,
            sol_id: str,
            command: BaseCommand,
            sol_info_mode: ApiSolInfoMode | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['sol'], value=sol_info_mode)
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='PATCH',
            url=f'{self._base_url}/sol/{sol_id}',
            params=params,
            json=command.serialize())

    def sol_command_batch_request(
            self, *,
            sol_id: str,
            commands: list[BaseCommand],
    ) -> Request:
        return Request(
            client=self,
            method='POST',
            url=f'{self._base_url}/sol/{sol_id}/batch',
            json=[c.serialize() for c in commands])

    # Development-specific requests
    def check_sol(self, *, sol_id: str) -> None:
        resp = self.check_sol_request(sol_id=sol_id).send()
        if resp.status_code != 200:
            raise ApiSolCheckError

    def check_sol_request(self, *, sol_id: str) -> Request:
        return Request(
            client=self,
            method='GET',
            url=f'{self._base_url}/sol/{sol_id}/check')

    def benchmark_sol_request(self, *, sol_id: str, command: dict) -> Request:
        return Request(
            client=self,
            method='POST',
            url=f'{self._base_url}/sol/{sol_id}/benchmark',
            json=command)
