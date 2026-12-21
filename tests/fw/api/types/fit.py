import typing

from fw.api.commands import (
    FitCtlCharacterUnsetCmd,
    FitCtlFitChangeCmd,
    FitCtlShipUnsetCmd,
    FitCtlStanceUnsetCmd,
    ItemCtlBoosterAddCmd,
    ItemCtlCharacterSetCmd,
    ItemCtlDroneAddCmd,
    ItemCtlFighterAddCmd,
    ItemCtlFwEffectAddCmd,
    ItemCtlImplantAddCmd,
    ItemCtlItemAutodetectAddCmd,
    ItemCtlModuleAddCmd,
    ItemCtlRigAddCmd,
    ItemCtlServiceAddCmd,
    ItemCtlShipSetCmd,
    ItemCtlSkillAddCmd,
    ItemCtlStanceSetCmd,
    ItemCtlSubsystemAddCmd,
)
from fw.api.types.batches.fit import FitCmdBatchCtx
from fw.api.types.dps_profile import DpsProfile
from fw.api.types.helpers import try_items_http_to_fw
from fw.api.types.item import AddMode, Item
from fw.api.types.opt import FitOptDmgResult
from fw.api.types.stats import FitStats
from fw.api.types.validation import FitValResult, SolValResult
from fw.consts import (
    ApiFitInfoMode,
    ApiItemInfoMode,
    ApiMinionState,
    ApiModuleState,
    ApiRmMode,
    ApiServiceState,
    ApiValResultMode,
    Rack,
)
from fw.util import Absent, AttrDict, AttrHookDef, Default, NttOrdered, is_subset

if typing.TYPE_CHECKING:
    from fw.aliases import JsonPredicate, ReqHook
    from fw.api import ApiClient
    from fw.api.aliases import DpsProfileAlias, MutaAdd
    from fw.api.types.opt import OptDmgCandidateMutated
    from fw.api.types.stats import FitStatsOptions, StatDmgItemKinds, StatTime
    from fw.api.types.validation import ValOptions
    from fw.consts import ApiEffMode, ApiNpcProp, ApiOptionalReload, ApiRearmMinion, ApiStatCrits
    from fw.response import Response


class Fit(AttrDict):

    def __init__(self, *, client: ApiClient, data: dict, sol_id: str) -> None:

        def mk_item(data: dict) -> Item:
            return Item(client=client, data=data, sol_id=sol_id)

        def mk_items(data: list[dict]) -> dict[str, Item]:
            return {i['id']: mk_item(data=i) for i in data}

        super().__init__(data=data, hooks={
            'character': AttrHookDef(func=lambda d: mk_item(data=d)),
            'skills': AttrHookDef(func=lambda d: mk_items(data=d)),
            'implants': AttrHookDef(func=lambda d: mk_items(data=d)),
            'boosters': AttrHookDef(func=lambda d: mk_items(data=d)),
            'ship': AttrHookDef(func=lambda d: mk_item(data=d)),
            'stance': AttrHookDef(func=lambda d: mk_item(data=d)),
            'modules': AttrHookDef(func=lambda d: AttrDict(data=d, hooks={
                rack.value: AttrHookDef(func=lambda ms: NttOrdered(None if m is None else AttrDict(data=m) for m in ms))
                for rack in Rack})),
            'subsystems': AttrHookDef(func=lambda d: mk_items(data=d)),
            'rigs': AttrHookDef(func=lambda rs: NttOrdered(None if r is None else AttrDict(data=r) for r in rs)),
            'services': AttrHookDef(func=lambda ss: NttOrdered(None if s is None else AttrDict(data=s) for s in ss)),
            'drones': AttrHookDef(func=lambda d: mk_items(data=d)),
            'fighters': AttrHookDef(func=lambda d: mk_items(data=d)),
            'fw_effects': AttrHookDef(func=lambda d: mk_items(data=d)),
            'reactive_incoming_dps': AttrHookDef(func=lambda dp: DpsProfile(data=dp))})
        self._client = client
        self._sol_id = sol_id

    def batch(
            self, *,
            hook_req: ReqHook | None = None,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> FitCmdBatchCtx:
        return FitCmdBatchCtx(
            client=self._client,
            sol_id=self._sol_id,
            fit_id=self.id,
            hook_req=hook_req,
            status_code=status_code,
            json_predicate=json_predicate)

    def update(
            self, *,
            fit_info_mode: ApiFitInfoMode | type[Absent] = ApiFitInfoMode.full,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Fit | None:
        resp = self._client.get_fit_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            self._data = resp.json()
            return self
        return None

    def remove(
            self, *,
            status_code: int = 204,
            json_predicate: JsonPredicate = None,
    ) -> None:
        resp = self._client.remove_fit_request(sol_id=self._sol_id, fit_id=self.id).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)

    def get_stats(
            self, *,
            options: FitStatsOptions | type[Absent],
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> FitStats | None:
        resp = self._client.get_fit_stats_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            options=options).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            return FitStats(data=resp.json()['fit'])
        return None

    def validate(
            self, *,
            options: ValOptions | type[Absent],
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> FitValResult | None:
        resp_simple = self.__validate_fit(
            options=options,
            val_result_mode=ApiValResultMode.simple,
            status_code=status_code,
            json_predicate=json_predicate)
        resp_detailed = self.__validate_fit(
            options=options,
            val_result_mode=ApiValResultMode.detailed,
            status_code=status_code,
            json_predicate=json_predicate)
        if resp_simple.status_code == 200 and resp_detailed.status_code == 200:
            # Ensure simple results are consistent with full results
            result_simple = FitValResult(data=resp_simple.json())
            result_detailed = FitValResult(data=resp_detailed.json())
            assert result_simple.passed is result_detailed.passed
            assert is_subset(smaller=result_simple.get_raw(), larger=result_detailed.get_raw()) is True
            # Ensure sol validation results are consistent with fit validation results
            resp_sol_detailed = self.__validate_sol(
                fit_ids=[self.id],
                options=options,
                val_result_mode=ApiValResultMode.detailed,
                status_code=200,
                json_predicate=None)
            result_sol_detailed = SolValResult(data=resp_sol_detailed.json())
            # If fit validation passed, fit shouldn't be in results for detailed sol validation
            # results.
            if result_detailed.passed:
                assert self.id not in result_sol_detailed.fits
            # If fit validation failed, data in sol validation should match to data in fit
            # validation, and fast solar system validation should also fail
            else:
                assert result_sol_detailed.fits[self.id].compare(other=result_detailed.details) is True
                resp_sol_simple = self.__validate_sol(
                    fit_ids=[self.id],
                    options=options,
                    val_result_mode=ApiValResultMode.simple,
                    status_code=200,
                    json_predicate=None)
                result_sol_simple = SolValResult(data=resp_sol_simple.json())
                assert result_sol_simple.passed is False
            return result_detailed
        return None

    def validate_single(
            self, *,
            options: ValOptions | type[Absent],
            val_result_mode: ApiValResultMode | type[Absent] = Absent,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> FitValResult | None:
        resp = self.__validate_fit(
            options=options,
            val_result_mode=val_result_mode,
            status_code=status_code,
            json_predicate=json_predicate)
        if resp.status_code == 200:
            return FitValResult(data=resp.json())
        return None

    def __validate_fit(
            self, *,
            options: ValOptions | type[Absent],
            val_result_mode: ApiValResultMode | type[Absent],
            status_code: int,
            json_predicate: JsonPredicate,
    ) -> Response:
        resp = self._client.validate_fit_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            options=options,
            val_result_mode=val_result_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        return resp

    def __validate_sol(
            self, *,
            fit_ids: list[str],
            options: ValOptions | type[Absent],
            val_result_mode: ApiValResultMode | type[Absent],
            status_code: int,
            json_predicate: JsonPredicate,
    ) -> Response:
        resp = self._client.validate_sol_request(
            sol_id=self._sol_id,
            fit_ids=fit_ids,
            options=options,
            val_result_mode=val_result_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        return resp

    def try_fit_items(
            self, *,
            type_ids: list[int],
            val_options: ValOptions | type[Absent],
            ignore_current_fails: bool | type[Absent] = Absent,
            max_count: int | type[Absent] = Absent,
            state_add_module_max: ApiModuleState | type[Absent] = Absent,
            state_add_drone: ApiMinionState | type[Absent] = Absent,
            state_add_fighter: ApiMinionState | type[Absent] = Absent,
            state_change_drone: ApiMinionState | type[Absent] = Absent,
            state_change_fighter: ApiMinionState | type[Absent] = Absent,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> dict[int, int] | None:
        resp = self._client.try_fit_items_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            val_options=val_options,
            ignore_current_fails=ignore_current_fails,
            max_count=max_count,
            state_add_module_max=state_add_module_max,
            state_add_drone=state_add_drone,
            state_add_fighter=state_add_fighter,
            state_change_drone=state_change_drone,
            state_change_fighter=state_change_fighter,
            type_ids=type_ids).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            return try_items_http_to_fw(data=resp.json())
        return None

    def check_try_fit_items(
            self, *,
            val_options: ValOptions,
            ignore_current_fails: bool | type[Absent] = Absent,
            passing: list[int],
            failing: list[int],
    ) -> None:
        returned = self.try_fit_items(
            type_ids=[*passing, *failing],
            val_options=val_options,
            ignore_current_fails=ignore_current_fails)
        # Without max count, each passing type is tried once
        assert returned == dict.fromkeys(passing, 1)

    def opt_fit_dmg(
            self, *,
            budget: float,
            candidates_unlimited: dict[int, float] | type[Absent] = Absent,
            candidates_mutated: list[OptDmgCandidateMutated] | type[Absent] = Absent,
            slot_limit: int | type[Absent] = Absent,
            stat_item_kinds: StatDmgItemKinds | type[Absent] = Absent,
            stat_time: StatTime | type[Absent] = Absent,
            stat_crits: ApiStatCrits | type[Absent] = Absent,
            stat_projectee_item_id: str | type[Absent] = Absent,
            val_options: ValOptions | type[Absent] = Absent,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> FitOptDmgResult | None:
        resp = self._client.opt_fit_dmg_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            candidates_unlimited=candidates_unlimited,
            candidates_mutated=candidates_mutated,
            budget=budget,
            slot_limit=slot_limit,
            stat_item_kinds=stat_item_kinds,
            stat_time=stat_time,
            stat_crits=stat_crits,
            stat_projectee_item_id=stat_projectee_item_id,
            val_options=val_options).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            return FitOptDmgResult(data=resp.json())
        return None

    def change(
            self, *,
            fleet_id: str | type[Absent] | None = Absent,
            sec_status: float | type[Absent] = Absent,
            reactive_incoming_dps: DpsProfileAlias | type[Absent] | None = Absent,
            fit_info_mode: ApiFitInfoMode | type[Absent] = ApiFitInfoMode.full,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Fit | None:
        command = FitCtlFitChangeCmd(
            fleet_id=fleet_id,
            sec_status=sec_status,
            reactive_incoming_dps=reactive_incoming_dps)
        resp = self._client.fit_command_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            command=command,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            self._data = resp.json()
            return self
        return None

    # Item methods
    def autodetect_add_item(
            self, *,
            type_id: int,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlItemAutodetectAddCmd(
            fit_id=self.id,
            type_id=type_id)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def remove_item(
            self, *,
            item_id: str,
            rm_mode: ApiRmMode | type[Absent] = Absent,
            status_code: int = 204,
            json_predicate: JsonPredicate = None,
    ) -> None:
        resp = self._client.remove_item_request(sol_id=self._sol_id, item_id=item_id, rm_mode=rm_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)

    def add_booster(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            side_effects: dict[int | str, bool] | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlBoosterAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            side_effects=side_effects,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def set_character(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlCharacterSetCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def unset_character(
            self, *,
            fit_info_mode: ApiFitInfoMode | type[Absent] = ApiFitInfoMode.full,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Fit | None:
        command = FitCtlCharacterUnsetCmd()
        resp = self._client.fit_command_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            command=command,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            self._data = resp.json()
            return self
        return None

    def add_drone(
            self, *,
            type_id: int,
            state: ApiMinionState = ApiMinionState.in_bay,
            mutation: MutaAdd | type[Absent] = Absent,
            npc_prop_override: ApiNpcProp | type[Absent] = Absent,
            proj_item_ids: list[str] | type[Absent] = Absent,
            coordinates: tuple[float, float, float] | type[Absent] = Absent,
            movement: tuple[float, float, float] | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlDroneAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            mutation=mutation,
            npc_prop_override=npc_prop_override,
            proj_item_ids=proj_item_ids,
            coordinates=coordinates,
            movement=movement,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_fighter(
            self, *,
            type_id: int,
            state: ApiMinionState = ApiMinionState.in_bay,
            count_override: int | type[Absent] = Absent,
            abilities: dict[int, bool] | type[Absent] = Absent,
            rearm_minion_override: ApiRearmMinion | type[Absent] = Absent,
            proj_item_ids: list[str] | type[Absent] = Absent,
            coordinates: tuple[float, float, float] | type[Absent] = Absent,
            movement: tuple[float, float, float] | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlFighterAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            count_override=count_override,
            abilities=abilities,
            rearm_minion_override=rearm_minion_override,
            proj_item_ids=proj_item_ids,
            coordinates=coordinates,
            movement=movement,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_fw_effect(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlFwEffectAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_implant(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlImplantAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_module(
            self, *,
            type_id: int,
            rack: Rack = Rack.high,
            add_mode: AddMode | type[Absent | Default] = Default,
            state: ApiModuleState = ApiModuleState.offline,
            mutation: MutaAdd | type[Absent] = Absent,
            charge_type_id: int | type[Absent] = Absent,
            spool_override: str | type[Absent] = Absent,
            optional_reload_override: ApiOptionalReload | type[Absent] = Absent,
            proj_item_ids: list[str] | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        if add_mode is Default:
            add_mode = AddMode.equip()
        command = ItemCtlModuleAddCmd(
            fit_id=self.id,
            type_id=type_id,
            rack=rack,
            add_mode=add_mode,
            state=state,
            mutation=mutation,
            charge_type_id=charge_type_id,
            spool_override=spool_override,
            optional_reload_override=optional_reload_override,
            proj_item_ids=proj_item_ids,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_rig(
            self, *,
            type_id: int,
            add_mode: AddMode | type[Absent | Default] = Default,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        if add_mode is Default:
            add_mode = AddMode.equip()
        command = ItemCtlRigAddCmd(
            fit_id=self.id,
            type_id=type_id,
            add_mode=add_mode,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def add_service(
            self, *,
            type_id: int,
            add_mode: AddMode | type[Absent | Default] = Default,
            state: ApiServiceState = ApiServiceState.offline,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        if add_mode is Default:
            add_mode = AddMode.equip()
        command = ItemCtlServiceAddCmd(
            fit_id=self.id,
            type_id=type_id,
            add_mode=add_mode,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def set_ship(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            coordinates: tuple[float, float, float] | type[Absent] = Absent,
            movement: tuple[float, float, float] | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlShipSetCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            coordinates=coordinates,
            movement=movement,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def unset_ship(
            self, *,
            fit_info_mode: ApiFitInfoMode | type[Absent] = ApiFitInfoMode.full,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Fit | None:
        command = FitCtlShipUnsetCmd()
        resp = self._client.fit_command_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            command=command,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            self._data = resp.json()
            return self
        return None

    def add_skill(
            self, *,
            type_id: int,
            level: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlSkillAddCmd(
            fit_id=self.id,
            type_id=type_id,
            level=level,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def set_stance(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlStanceSetCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None

    def unset_stance(
            self, *,
            fit_info_mode: ApiFitInfoMode | type[Absent] = ApiFitInfoMode.full,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 200,
            json_predicate: JsonPredicate = None,
    ) -> Fit | None:
        command = FitCtlStanceUnsetCmd()
        resp = self._client.fit_command_request(
            sol_id=self._sol_id,
            fit_id=self.id,
            command=command,
            fit_info_mode=fit_info_mode,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 200:
            self._data = resp.json()
            return self
        return None

    def add_subsystem(
            self, *,
            type_id: int,
            state: bool | type[Absent] = Absent,
            effect_modes: dict[int | str, ApiEffMode] | type[Absent] = Absent,
            item_info_mode: ApiItemInfoMode | type[Absent] = ApiItemInfoMode.id,
            status_code: int = 201,
            json_predicate: JsonPredicate = None,
    ) -> Item | None:
        command = ItemCtlSubsystemAddCmd(
            fit_id=self.id,
            type_id=type_id,
            state=state,
            effect_modes=effect_modes)
        resp = self._client.item_command_add_request(
            sol_id=self._sol_id,
            command=command,
            item_info_mode=item_info_mode).send()
        self._client.check_sol(sol_id=self._sol_id)
        resp.check(status_code=status_code, json_predicate=json_predicate)
        if resp.status_code == 201:
            return Item(client=self._client, data=resp.json(), sol_id=self._sol_id)
        return None
