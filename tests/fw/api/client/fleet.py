import typing

from fw.api.commands import FleetCtlFleetAddCmd, FleetCtlFleetChangeCmd
from fw.api.types import FleetStatsOptions
from fw.request import Request
from fw.util import Absent, conditional_insert
from .base import ApiClientBase

if typing.TYPE_CHECKING:
    from fw.api.aliases import StateChanges
    from fw.consts import ApiFitInfoMode, ApiFleetInfoMode, ApiItemInfoMode, ApiModuleState


class ApiClientFleet(ApiClientBase):

    def get_fleet_request(
            self, *,
            sol_id: str,
            fleet_id: str,
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
            fit_info_mode: ApiFitInfoMode | type[Absent],
            item_info_mode: ApiItemInfoMode | type[Absent],
    ) -> Request:
        params = {}
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        conditional_insert(container=params, path=['fit'], value=fit_info_mode)
        conditional_insert(container=params, path=['item'], value=item_info_mode)
        return Request(
            client=self,
            method='GET',
            url=f'{self._base_url}/sol/{sol_id}/fleet/{fleet_id}',
            params=params)

    def get_fleet_stats_request(
            self, *,
            sol_id: str,
            fleet_id: str,
            options: FleetStatsOptions | type[Absent],
            state_change_module: StateChanges[ApiModuleState] | type[Absent],
    ) -> Request:
        body = {}
        if isinstance(options, FleetStatsOptions):
            body['fleet_options'] = options.to_dict()
        conditional_insert(container=body, path=['state_change_module'], value=state_change_module)
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/fleet/{fleet_id}/stats'}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def create_fleet_request(
            self, *,
            sol_id: str,
            fit_ids: list[str] | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
    ) -> Request:
        # Body
        body = FleetCtlFleetAddCmd(fit_ids=fit_ids).serialize()
        # Params
        params = {}
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        # Make request
        kwargs = {
            'method': 'POST',
            'url': f'{self._base_url}/sol/{sol_id}/fleet',
            'params': params}
        # Intentionally send request without body when we don't need it, to test case when the
        # server receives no content-type header
        if body:
            kwargs['json'] = body
        return Request(client=self, **kwargs)

    def change_fleet_request(
            self, *,
            sol_id: str,
            fleet_id: str,
            add_fit_ids: list[str] | type[Absent],
            rm_fit_ids: list[str] | type[Absent],
            fleet_info_mode: ApiFleetInfoMode | type[Absent],
    ) -> Request:
        body = FleetCtlFleetChangeCmd(
            add_fit_ids=add_fit_ids,
            rm_fit_ids=rm_fit_ids).serialize()
        params = {}
        conditional_insert(container=params, path=['fleet'], value=fleet_info_mode)
        return Request(
            client=self,
            method='PATCH',
            url=f'{self._base_url}/sol/{sol_id}/fleet/{fleet_id}',
            params=params,
            json=body)

    def remove_fleet_request(
            self, *,
            sol_id: str,
            fleet_id: str,
    ) -> Request:
        return Request(
            client=self,
            method='DELETE',
            url=f'{self._base_url}/sol/{sol_id}/fleet/{fleet_id}')
