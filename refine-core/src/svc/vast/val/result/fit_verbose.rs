use crate::{
    ItemId,
    val::{
        ValActivationBlockedFail, ValCapitalModFail, ValChargeGroupFail, ValChargeSizeFail, ValChargeVolumeFail,
        ValCloakingBlockedFail, ValDroneGroupFail, ValEffectCycleFail, ValEffectSecZoneFail, ValEffectStopperFail,
        ValFailItemIterator, ValFighterSquadSizeFail, ValItemKindFail, ValItemSecZoneFail, ValItemVsShipKindFail,
        ValKind, ValMaxGroupFail, ValMaxTypeFail, ValModuleStateFail, ValNotLoadedItemFail, ValOverloadSkillFail,
        ValProjFilterFail, ValProjImmunityFail, ValResourceFail, ValResult, ValRigSizeFail, ValShipLimitFail,
        ValShipStanceFail, ValSlotCountFail, ValSlotIndexFail, ValSrqFail, ValUnusableCapFail, ValUnusableResFail,
        ValUnusableSlotFail,
    },
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Validation result for a fit.
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct ValResultFit {
    // Generic
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub not_loaded_item: ValResult<ValNotLoadedItemFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub item_kind: ValResult<ValItemKindFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub skill_reqs: ValResult<ValSrqFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub effect_charges: ValResult<ValEffectCycleFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub effect_duration: ValResult<ValEffectCycleFail> = ValResult::NotRequested,
    // Implants/boosters
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub implant_slot_index: ValResult<ValSlotIndexFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub booster_slot_index: ValResult<ValSlotIndexFail> = ValResult::NotRequested,
    // Shared between mod-alike items
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub cpu_optimistic: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub cpu_pessimistic: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub powergrid_optimistic: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub powergrid_pessimistic: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub ship_limit: ValResult<ValShipLimitFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub max_group_fitted: ValResult<ValMaxGroupFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub max_group_online: ValResult<ValMaxGroupFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub max_group_active: ValResult<ValMaxGroupFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub max_type_fitted: ValResult<ValMaxTypeFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub item_vs_ship_kind: ValResult<ValItemVsShipKindFail> = ValResult::NotRequested,
    // Modules
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub high_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub mid_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub low_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub turret_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launcher_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub module_state: ValResult<ValModuleStateFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub capital_module: ValResult<ValCapitalModFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub overload_skill: ValResult<ValOverloadSkillFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unusable_cap: ValResult<ValUnusableCapFail> = ValResult::NotRequested,
    // Charges
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub charge_group: ValResult<ValChargeGroupFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub charge_size: ValResult<ValChargeSizeFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub charge_volume: ValResult<ValChargeVolumeFail> = ValResult::NotRequested,
    // Rigs
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub rig_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub calibration: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub rig_size: ValResult<ValRigSizeFail> = ValResult::NotRequested,
    // Services
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub service_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    // T3 subsystems/stances
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub subsystem_slot_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub subsystem_slot_index: ValResult<ValSlotIndexFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub ship_stance: ValResult<ValShipStanceFail> = ValResult::NotRequested,
    // Drones
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub drone_bay: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_drone_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub drone_bandwidth_current: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub drone_bandwidth_potential: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_drone_slot: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_drone_bandwidth: ValResult<ValUnusableResFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub drone_group: ValResult<ValDroneGroupFail> = ValResult::NotRequested,
    // Fighters
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub fighter_bay_all: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub fighter_bay_inbay: ValResult<ValResourceFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_heavy_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_light_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_support_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_st_heavy_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_st_light_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub launched_st_support_fighter_count: ValResult<ValSlotCountFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_heavy_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_light_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_support_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_st_heavy_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_st_light_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub unlaunchable_st_support_fighter: ValResult<ValUnusableSlotFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub fighter_squad_size: ValResult<ValFighterSquadSizeFail> = ValResult::NotRequested,
    // Projection, destination side
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub activation_blocked: ValResult<ValActivationBlockedFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub effect_stopper: ValResult<ValEffectStopperFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub cloaking_blocked: ValResult<ValCloakingBlockedFail> = ValResult::NotRequested,
    // Projection, source side
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub projectee_filter: ValResult<ValProjFilterFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub assist_immunity: ValResult<ValProjImmunityFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub offense_immunity: ValResult<ValProjImmunityFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub resist_immunity: ValResult<ValProjImmunityFail> = ValResult::NotRequested,
    // Sec zone
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_fitted: ValResult<ValItemSecZoneFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_online: ValResult<ValItemSecZoneFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_active: ValResult<ValItemSecZoneFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_unonlineable: ValResult<ValItemSecZoneFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_unactivable: ValResult<ValItemSecZoneFail> = ValResult::NotRequested,
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "ValResult::is_not_failed"))]
    pub sec_zone_effect: ValResult<ValEffectSecZoneFail> = ValResult::NotRequested,
}
impl ValResultFit {
    pub fn all_passed(&self) -> bool {
        self.iter_results().all(|(_, result)| !result.is_failed())
    }
    /// Iterate over IDs of items which fail validations, grouped by validation.
    ///
    /// Items passed as known failures are not among them.
    pub fn iter_failed_item_ids(&self) -> impl Iterator<Item = (ValKind, Vec<ItemId>)> {
        (self.iter_results()).filter_map(|(kind, result)| Some((kind, result.get_item_ids()?)))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ValResultFit {
    fn iter_results(&self) -> impl Iterator<Item = (ValKind, &dyn AnyResult)> {
        let Self {
            // Generic
            not_loaded_item,
            item_kind,
            skill_reqs,
            effect_charges,
            effect_duration,
            // Implants/boosters
            implant_slot_index,
            booster_slot_index,
            // Shared between mod-alike items
            cpu_optimistic,
            cpu_pessimistic,
            powergrid_optimistic,
            powergrid_pessimistic,
            ship_limit,
            max_group_fitted,
            max_group_online,
            max_group_active,
            max_type_fitted,
            item_vs_ship_kind,
            // Modules
            high_slot_count,
            mid_slot_count,
            low_slot_count,
            turret_slot_count,
            launcher_slot_count,
            module_state,
            capital_module,
            overload_skill,
            unusable_cap,
            // Charges
            charge_group,
            charge_size,
            charge_volume,
            // Rigs
            rig_slot_count,
            calibration,
            rig_size,
            // Services
            service_slot_count,
            // T3 subsystems/stances
            subsystem_slot_count,
            subsystem_slot_index,
            ship_stance,
            // Drones
            drone_bay,
            launched_drone_count,
            drone_bandwidth_current,
            drone_bandwidth_potential,
            unlaunchable_drone_slot,
            unlaunchable_drone_bandwidth,
            drone_group,
            // Fighters
            fighter_bay_all,
            fighter_bay_inbay,
            launched_fighter_count,
            launched_heavy_fighter_count,
            launched_light_fighter_count,
            launched_support_fighter_count,
            launched_st_heavy_fighter_count,
            launched_st_light_fighter_count,
            launched_st_support_fighter_count,
            unlaunchable_fighter,
            unlaunchable_heavy_fighter,
            unlaunchable_light_fighter,
            unlaunchable_support_fighter,
            unlaunchable_st_heavy_fighter,
            unlaunchable_st_light_fighter,
            unlaunchable_st_support_fighter,
            fighter_squad_size,
            // Projection, destination side
            activation_blocked,
            effect_stopper,
            cloaking_blocked,
            // Projection, source side
            projectee_filter,
            assist_immunity,
            offense_immunity,
            resist_immunity,
            // Sec zone
            sec_zone_fitted,
            sec_zone_online,
            sec_zone_active,
            sec_zone_unonlineable,
            sec_zone_unactivable,
            sec_zone_effect,
        } = self;
        let results: [(ValKind, &dyn AnyResult); _] = [
            // Generic
            (ValKind::NotLoadedItem, not_loaded_item),
            (ValKind::ItemKind, item_kind),
            (ValKind::SkillReqs, skill_reqs),
            (ValKind::EffectCharges, effect_charges),
            (ValKind::EffectDuration, effect_duration),
            // Implants/boosters
            (ValKind::ImplantSlotIndex, implant_slot_index),
            (ValKind::BoosterSlotIndex, booster_slot_index),
            // Shared between mod-alike items
            (ValKind::CpuOptimistic, cpu_optimistic),
            (ValKind::CpuPessimistic, cpu_pessimistic),
            (ValKind::PowergridOptimistic, powergrid_optimistic),
            (ValKind::PowergridPessimistic, powergrid_pessimistic),
            (ValKind::ShipLimit, ship_limit),
            (ValKind::MaxGroupFitted, max_group_fitted),
            (ValKind::MaxGroupOnline, max_group_online),
            (ValKind::MaxGroupActive, max_group_active),
            (ValKind::MaxTypeFitted, max_type_fitted),
            (ValKind::ItemVsShipKind, item_vs_ship_kind),
            // Modules
            (ValKind::HighSlotCount, high_slot_count),
            (ValKind::MidSlotCount, mid_slot_count),
            (ValKind::LowSlotCount, low_slot_count),
            (ValKind::TurretSlotCount, turret_slot_count),
            (ValKind::LauncherSlotCount, launcher_slot_count),
            (ValKind::ModuleState, module_state),
            (ValKind::CapitalModule, capital_module),
            (ValKind::OverloadSkill, overload_skill),
            (ValKind::UnusableCap, unusable_cap),
            // Charges
            (ValKind::ChargeGroup, charge_group),
            (ValKind::ChargeSize, charge_size),
            (ValKind::ChargeVolume, charge_volume),
            // Rigs
            (ValKind::RigSlotCount, rig_slot_count),
            (ValKind::Calibration, calibration),
            (ValKind::RigSize, rig_size),
            // Services
            (ValKind::ServiceSlotCount, service_slot_count),
            // T3 subsystems/stances
            (ValKind::SubsystemSlotCount, subsystem_slot_count),
            (ValKind::SubsystemSlotIndex, subsystem_slot_index),
            (ValKind::ShipStance, ship_stance),
            // Drones
            (ValKind::DroneBay, drone_bay),
            (ValKind::LaunchedDroneCount, launched_drone_count),
            (ValKind::DroneBandwidthCurrent, drone_bandwidth_current),
            (ValKind::DroneBandwidthPotential, drone_bandwidth_potential),
            (ValKind::UnlaunchableDroneSlot, unlaunchable_drone_slot),
            (ValKind::UnlaunchableDroneBandwidth, unlaunchable_drone_bandwidth),
            (ValKind::DroneGroup, drone_group),
            // Fighters
            (ValKind::FighterBayAll, fighter_bay_all),
            (ValKind::FighterBayInbay, fighter_bay_inbay),
            (ValKind::LaunchedFighterCount, launched_fighter_count),
            (ValKind::LaunchedHeavyFighterCount, launched_heavy_fighter_count),
            (ValKind::LaunchedLightFighterCount, launched_light_fighter_count),
            (ValKind::LaunchedSupportFighterCount, launched_support_fighter_count),
            (ValKind::LaunchedStHeavyFighterCount, launched_st_heavy_fighter_count),
            (ValKind::LaunchedStLightFighterCount, launched_st_light_fighter_count),
            (
                ValKind::LaunchedStSupportFighterCount,
                launched_st_support_fighter_count,
            ),
            (ValKind::UnlaunchableFighter, unlaunchable_fighter),
            (ValKind::UnlaunchableHeavyFighter, unlaunchable_heavy_fighter),
            (ValKind::UnlaunchableLightFighter, unlaunchable_light_fighter),
            (ValKind::UnlaunchableSupportFighter, unlaunchable_support_fighter),
            (ValKind::UnlaunchableStHeavyFighter, unlaunchable_st_heavy_fighter),
            (ValKind::UnlaunchableStLightFighter, unlaunchable_st_light_fighter),
            (ValKind::UnlaunchableStSupportFighter, unlaunchable_st_support_fighter),
            (ValKind::FighterSquadSize, fighter_squad_size),
            // Projection, destination side
            (ValKind::ActivationBlocked, activation_blocked),
            (ValKind::EffectStopper, effect_stopper),
            (ValKind::CloakingBlocked, cloaking_blocked),
            // Projection, source side
            (ValKind::ProjecteeFilter, projectee_filter),
            (ValKind::AssistImmunity, assist_immunity),
            (ValKind::OffenseImmunity, offense_immunity),
            (ValKind::ResistImmunity, resist_immunity),
            // Sec zone
            (ValKind::SecZoneFitted, sec_zone_fitted),
            (ValKind::SecZoneOnline, sec_zone_online),
            (ValKind::SecZoneActive, sec_zone_active),
            (ValKind::SecZoneUnonlineable, sec_zone_unonlineable),
            (ValKind::SecZoneUnactivable, sec_zone_unactivable),
            (ValKind::SecZoneEffect, sec_zone_effect),
        ];
        results.into_iter()
    }
    pub(crate) fn pdbw_passed(&self) -> bool {
        !self.drone_bandwidth_potential.is_failed() && !self.unlaunchable_drone_bandwidth.is_failed()
    }
}

/// Result of any validation, whatever its failure details are.
trait AnyResult {
    fn is_failed(&self) -> bool;
    /// Get items which fail the validation, if it is failed.
    fn get_item_ids(&self) -> Option<Vec<ItemId>>;
}
impl<T> AnyResult for ValResult<T>
where
    T: ValFailItemIterator,
{
    fn is_failed(&self) -> bool {
        self.is_failed()
    }
    fn get_item_ids(&self) -> Option<Vec<ItemId>> {
        self.get_failure().map(|failure| failure.iter_item_ids().collect())
    }
}
