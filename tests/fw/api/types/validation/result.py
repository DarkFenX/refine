from fw.util import AttrDict, AttrHookDef
from .val_activation_blocked import ValActivationBlockedIssue
from .val_capital_module import ValCapModuleIssue
from .val_charge_group import ValChargeGroupIssue
from .val_charge_size import ValChargeSizeIssue
from .val_charge_volume import ValChargeVolumeIssue
from .val_drone_group import ValDroneGroupIssue
from .val_effect_stopper import ValEffectStopperIssue
from .val_fighter_squad_size import ValFighterSquadSizeIssue
from .val_item_kind import ValItemKindIssue
from .val_item_vs_ship_kind import ValItemVsShipKindIssue
from .val_max_group import ValMaxGroupIssue
from .val_max_type import ValMaxTypeIssue
from .val_module_state import ValModuleStateIssue
from .val_not_loaded_item import ValNotLoadedItemIssue
from .val_overload_skill import ValOverloadSkillIssue
from .val_proj_immunity import ValProjImmunityIssue
from .val_projectee_filter import ValProjFilterIssue
from .val_resources import ValResourceIssue
from .val_rig_size import ValRigSizeIssue
from .val_sec_zone_effect import ValEffectSecZoneIssue
from .val_sec_zone_item import ValItemSecZoneIssue
from .val_ship_limit import ValShipLimitIssue
from .val_ship_stance import ValShipStanceIssue
from .val_skill_reqs import ValSrqIssue
from .val_slot_count import ValSlotCountIssue
from .val_slot_index import ValSlotIndexIssue
from .val_unusable_cap import ValUnusableCapIssue
from .val_unusable_resource import ValUnusableResIssue
from .val_unusable_slot import ValUnusableSlotIssue


class SolValResult(AttrDict):

    def __init__(self, *, data: dict) -> None:
        super().__init__(data=data, hooks={'details': AttrHookDef(func=lambda d: SolValDetails(data=d))})

    @property
    def fits(self) -> dict[str, FitValDetails]:
        details = getattr(self, 'details', AttrDict(data={}))
        return getattr(details, 'fits', {})


class SolValDetails(AttrDict):

    def __init__(self, *, data: dict) -> None:
        super().__init__(data=data, hooks={
            'fits': AttrHookDef(func=lambda d: {k: FitValDetails(data=v) for k, v in d.items()}),
            'not_loaded_item': AttrHookDef(func=lambda d: ValNotLoadedItemIssue(data=d))})


class FitValResult(AttrDict):

    def __init__(self, *, data: dict) -> None:
        super().__init__(data=data, hooks={'details': AttrHookDef(func=lambda d: FitValDetails(data=d))})


class FitValDetails(AttrDict):

    def __init__(self, *, data: dict) -> None:
        super().__init__(data=data, hooks={
            # Generic
            'not_loaded_item': AttrHookDef(func=lambda d: ValNotLoadedItemIssue(data=d)),
            'item_kind': AttrHookDef(func=lambda d: ValItemKindIssue(data=d)),
            'skill_reqs': AttrHookDef(func=lambda d: ValSrqIssue(data=d)),
            # Implants/boosters
            'implant_slot_index': AttrHookDef(func=lambda d: ValSlotIndexIssue(data=d)),
            'booster_slot_index': AttrHookDef(func=lambda d: ValSlotIndexIssue(data=d)),
            # Shared between mod-alike items
            'cpu': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'powergrid': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'ship_limit': AttrHookDef(func=lambda d: ValShipLimitIssue(data=d)),
            'max_group_fitted': AttrHookDef(func=lambda d: ValMaxGroupIssue(data=d)),
            'max_group_online': AttrHookDef(func=lambda d: ValMaxGroupIssue(data=d)),
            'max_group_active': AttrHookDef(func=lambda d: ValMaxGroupIssue(data=d)),
            'max_type_fitted': AttrHookDef(func=lambda d: ValMaxTypeIssue(data=d)),
            'item_vs_ship_kind': AttrHookDef(func=lambda d: ValItemVsShipKindIssue(data=d)),
            # Modules
            'high_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'mid_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'low_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'turret_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launcher_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'module_state': AttrHookDef(func=lambda d: ValModuleStateIssue(data=d)),
            'capital_module': AttrHookDef(func=lambda d: ValCapModuleIssue(data=d)),
            'overload_skill': AttrHookDef(func=lambda d: ValOverloadSkillIssue(data=d)),
            'unusable_cap': AttrHookDef(func=lambda d: ValUnusableCapIssue(data=d)),
            # Charges
            'charge_group': AttrHookDef(func=lambda d: ValChargeGroupIssue(data=d)),
            'charge_size': AttrHookDef(func=lambda d: ValChargeSizeIssue(data=d)),
            'charge_volume': AttrHookDef(func=lambda d: ValChargeVolumeIssue(data=d)),
            # Rigs
            'rig_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'calibration': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'rig_size': AttrHookDef(func=lambda d: ValRigSizeIssue(data=d)),
            # Services
            'service_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            # T3 subsystems/stances
            'subsystem_slot_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'subsystem_slot_index': AttrHookDef(func=lambda d: ValSlotIndexIssue(data=d)),
            'ship_stance': AttrHookDef(func=lambda d: ValShipStanceIssue(data=d)),
            # Drones
            'drone_bay': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'launched_drone_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'drone_bandwidth_current': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'drone_bandwidth_potential': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'unlaunchable_drone_slot': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_drone_bandwidth': AttrHookDef(func=lambda d: ValUnusableResIssue(data=d)),
            'drone_group': AttrHookDef(func=lambda d: ValDroneGroupIssue(data=d)),
            # Fighters
            'fighter_bay_all': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'fighter_bay_inbay': AttrHookDef(func=lambda d: ValResourceIssue(data=d)),
            'launched_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_heavy_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_light_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_support_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_st_heavy_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_st_light_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'launched_st_support_fighter_count': AttrHookDef(func=lambda d: ValSlotCountIssue(data=d)),
            'unlaunchable_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_heavy_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_light_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_support_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_st_heavy_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_st_light_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'unlaunchable_st_support_fighter': AttrHookDef(func=lambda d: ValUnusableSlotIssue(data=d)),
            'fighter_squad_size': AttrHookDef(func=lambda d: ValFighterSquadSizeIssue(data=d)),
            # Projection, destination side
            'activation_blocked': AttrHookDef(func=lambda d: ValActivationBlockedIssue(data=d)),
            'effect_stopper': AttrHookDef(func=lambda d: ValEffectStopperIssue(data=d)),
            # Projection, source side
            'projectee_filter': AttrHookDef(func=lambda d: ValProjFilterIssue(data=d)),
            'assist_immunity': AttrHookDef(func=lambda d: ValProjImmunityIssue(data=d)),
            'offense_immunity': AttrHookDef(func=lambda d: ValProjImmunityIssue(data=d)),
            'resist_immunity': AttrHookDef(func=lambda d: ValProjImmunityIssue(data=d)),
            # Sec zone
            'sec_zone_fitted': AttrHookDef(func=lambda d: ValItemSecZoneIssue(data=d)),
            'sec_zone_online': AttrHookDef(func=lambda d: ValItemSecZoneIssue(data=d)),
            'sec_zone_active': AttrHookDef(func=lambda d: ValItemSecZoneIssue(data=d)),
            'sec_zone_unonlineable': AttrHookDef(func=lambda d: ValItemSecZoneIssue(data=d)),
            'sec_zone_unactivable': AttrHookDef(func=lambda d: ValItemSecZoneIssue(data=d)),
            'sec_zone_effect': AttrHookDef(func=lambda d: ValEffectSecZoneIssue(data=d))})
