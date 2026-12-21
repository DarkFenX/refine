import typing

from fw.api.commands import FitCtlFitAddCmd
from fw.api.types import ValOptions
from fw.request import Request
from fw.util import Absent, conditional_insert, dc_to_dict
from .base import ApiClientBase

if typing.TYPE_CHECKING:
    from fw.api.aliases import DpsProfileAlias
    from fw.api.commands import BaseCommand
    from fw.api.types import FitStatsOptions, OptDmgCandidateMutated, StatDmgItemKinds, StatTime
    from fw.consts import (
        ApiFitInfoMode,
        ApiItemInfoMode,
        ApiMinionState,
        ApiModuleState,
        ApiStatCrits,
        ApiValResultMode,
    )


class ApiClientFit(ApiClientBase):

    def get_fit_request(
            self, *,
            sol_id: str,
            fit_id: str,
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='GET',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}',
            params=params)

    def get_fit_stats_request(
            self, *,
            sol_id: str,
            fit_id: str,
            options: FitStatsOptions | type[Absent],
    ) -> Request:
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/fit/{fit_id}/stats'}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if options is not Absent:
            kwargs['json'] = {'fit_options': options.to_dict()}
        return Request(client=self, **kwargs)

    def validate_fit_request(
            self, *,
            sol_id: str,
            fit_id: str,
            options: ValOptions | type[Absent],
            val_result_mode: ApiValResultMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['validation'], value=val_result_mode)
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/fit/{fit_id}/validate',
            'params': params}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if options is not Absent:
            kwargs['json'] = options.to_dict()
        return Request(client=self, **kwargs)

    def try_fit_items_request(
            self, *,
            sol_id: str,
            fit_id: str,
            type_ids: list[int],
            val_options: ValOptions | type[Absent],
            ignore_current_fails: bool | type[Absent],
            max_count: int | type[Absent],
            state_add_module_max: ApiModuleState | type[Absent],
            state_add_drone: ApiMinionState | type[Absent],
            state_add_fighter: ApiMinionState | type[Absent],
            state_change_drone: ApiMinionState | type[Absent],
            state_change_fighter: ApiMinionState | type[Absent],
    ) -> Request:
        body = {'type_ids': type_ids}
        conditional_insert(
            container=body,
            path=['val_options'],
            value=val_options.to_dict() if isinstance(val_options, ValOptions) else val_options)
        conditional_insert(container=body, path=['ignore_current_fails'], value=ignore_current_fails)
        conditional_insert(container=body, path=['max_count'], value=max_count)
        conditional_insert(container=body, path=['state_add_module_max'], value=state_add_module_max)
        conditional_insert(container=body, path=['state_add_drone'], value=state_add_drone)
        conditional_insert(container=body, path=['state_add_fighter'], value=state_add_fighter)
        conditional_insert(container=body, path=['state_change_drone'], value=state_change_drone)
        conditional_insert(container=body, path=['state_change_fighter'], value=state_change_fighter)
        return Request(
            client=self,
            method='POST',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}/try-items',
            json=body)

    def opt_fit_dmg_request(
            self, *,
            sol_id: str,
            fit_id: str,
            candidates_unlimited: dict[int, float] | type[Absent],
            candidates_mutated: list[OptDmgCandidateMutated] | type[Absent],
            budget: float,
            slot_limit: int | type[Absent],
            stat_item_kinds: StatDmgItemKinds | type[Absent],
            stat_time: StatTime | type[Absent],
            stat_crits: ApiStatCrits | type[Absent],
            stat_projectee_item_id: str | type[Absent],
            val_options: ValOptions | type[Absent],
    ) -> Request:
        body = {'budget': budget}
        conditional_insert(container=body, path=['candidates_unlimited'], value=candidates_unlimited)
        if candidates_mutated is not Absent:
            body['candidates_mutated'] = [candidate.to_dict() for candidate in candidates_mutated]
        conditional_insert(container=body, path=['slot_limit'], value=slot_limit)
        if stat_item_kinds is not Absent:
            body['stat_item_kinds'] = dc_to_dict(stat_item_kinds)
        if stat_time is not Absent:
            body['stat_time'] = dc_to_dict(stat_time)
        conditional_insert(container=body, path=['stat_crits'], value=stat_crits)
        conditional_insert(container=body, path=['stat_projectee_item_id'], value=stat_projectee_item_id)
        if val_options is not Absent:
            body['val_options'] = val_options.to_dict()
        return Request(
            client=self,
            method='POST',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}/opt-dmg',
            json=body)

    def create_fit_request(
            self, *,
            sol_id: str,
            fleet_id: str | type[Absent],
            sec_status: float | type[Absent],
            reactive_incoming_dps: DpsProfileAlias | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        # Body
        body = FitCtlFitAddCmd(
            fleet_id=fleet_id,
            sec_status=sec_status,
            reactive_incoming_dps=reactive_incoming_dps).serialize()
        # Params
        params = {}
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        # Make request
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/fit',
            'params': params}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def remove_fit_request(
            self, *,
            sol_id: str,
            fit_id: str,
    ) -> Request:
        return Request(
            client=self,
            method='DELETE',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}')

    def fit_command_request(
            self, *,
            sol_id: str,
            fit_id: str,
            command: BaseCommand,
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='PATCH',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}',
            params=params,
            json=command.serialize())

    def fit_command_batch_request(
            self, *,
            sol_id: str,
            fit_id: str,
            commands: list[BaseCommand],
    ) -> Request:
        return Request(
            client=self,
            method='POST',
            url=f'{self._base_url}/sol/{sol_id}/fit/{fit_id}/batch',
            json=[c.serialize() for c in commands])
