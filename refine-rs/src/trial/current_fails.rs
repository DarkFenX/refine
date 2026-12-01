use crate::{
    OptionExt,
    val::{FitValResultDetails, ValEnabled, ValFailItemIterator, ValKind, ValOptions, ValResult},
};

pub(super) fn add_fails_to_kfs(val_options: &mut ValOptions, val_result: &FitValResultDetails) {
    let FitValResultDetails {
        not_loaded_item,
        item_kind,
        skill_reqs,
        implant_slot_index,
        booster_slot_index,
        cpu,
        powergrid,
        ship_limit,
        max_group_fitted,
        max_group_online,
        max_group_active,
        max_type_fitted,
        item_vs_ship_kind,
        high_slot_count,
        mid_slot_count,
        low_slot_count,
        turret_slot_count,
        launcher_slot_count,
        module_state,
        capital_module,
        overload_skill,
        unusable_cap,
        charge_group,
        charge_size,
        charge_volume,
        rig_slot_count,
        calibration,
        rig_size,
        service_slot_count,
        subsystem_slot_count,
        subsystem_slot_index,
        ship_stance,
        drone_bay,
        launched_drone_count,
        drone_bandwidth_current,
        drone_bandwidth_potential,
        unlaunchable_drone_slot,
        unlaunchable_drone_bandwidth,
        drone_group,
        fighter_bay_all,
        fighter_bay_inbay,
        launched_fighter_count,
        launched_light_fighter_count,
        launched_heavy_fighter_count,
        launched_support_fighter_count,
        launched_st_light_fighter_count,
        launched_st_heavy_fighter_count,
        launched_st_support_fighter_count,
        unlaunchable_fighter,
        unlaunchable_light_fighter,
        unlaunchable_heavy_fighter,
        unlaunchable_support_fighter,
        unlaunchable_st_light_fighter,
        unlaunchable_st_heavy_fighter,
        unlaunchable_st_support_fighter,
        fighter_squad_size,
        activation_blocked,
        effect_stopper,
        cloaking_blocked,
        projectee_filter,
        assist_immunity,
        offense_immunity,
        resist_immunity,
        sec_zone_fitted,
        sec_zone_online,
        sec_zone_active,
        sec_zone_unonlineable,
        sec_zone_unactivable,
        sec_zone_effect,
    } = val_result;
    add_kind_fails_to_kfs(val_options, ValKind::NotLoadedItem, not_loaded_item);
    add_kind_fails_to_kfs(val_options, ValKind::ItemKind, item_kind);
    add_kind_fails_to_kfs(val_options, ValKind::SkillReqs, skill_reqs);
    add_kind_fails_to_kfs(val_options, ValKind::ImplantSlotIndex, implant_slot_index);
    add_kind_fails_to_kfs(val_options, ValKind::BoosterSlotIndex, booster_slot_index);
    add_kind_fails_to_kfs(val_options, ValKind::Cpu, cpu);
    add_kind_fails_to_kfs(val_options, ValKind::Powergrid, powergrid);
    add_kind_fails_to_kfs(val_options, ValKind::ShipLimit, ship_limit);
    add_kind_fails_to_kfs(val_options, ValKind::MaxGroupFitted, max_group_fitted);
    add_kind_fails_to_kfs(val_options, ValKind::MaxGroupOnline, max_group_online);
    add_kind_fails_to_kfs(val_options, ValKind::MaxGroupActive, max_group_active);
    add_kind_fails_to_kfs(val_options, ValKind::MaxTypeFitted, max_type_fitted);
    add_kind_fails_to_kfs(val_options, ValKind::ItemVsShipKind, item_vs_ship_kind);
    add_kind_fails_to_kfs(val_options, ValKind::HighSlotCount, high_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::MidSlotCount, mid_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::LowSlotCount, low_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::TurretSlotCount, turret_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::LauncherSlotCount, launcher_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::ModuleState, module_state);
    add_kind_fails_to_kfs(val_options, ValKind::CapitalModule, capital_module);
    add_kind_fails_to_kfs(val_options, ValKind::OverloadSkill, overload_skill);
    add_kind_fails_to_kfs(val_options, ValKind::UnusableCap, unusable_cap);
    add_kind_fails_to_kfs(val_options, ValKind::ChargeGroup, charge_group);
    add_kind_fails_to_kfs(val_options, ValKind::ChargeSize, charge_size);
    add_kind_fails_to_kfs(val_options, ValKind::ChargeVolume, charge_volume);
    add_kind_fails_to_kfs(val_options, ValKind::RigSlotCount, rig_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::Calibration, calibration);
    add_kind_fails_to_kfs(val_options, ValKind::RigSize, rig_size);
    add_kind_fails_to_kfs(val_options, ValKind::ServiceSlotCount, service_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::SubsystemSlotCount, subsystem_slot_count);
    add_kind_fails_to_kfs(val_options, ValKind::SubsystemSlotIndex, subsystem_slot_index);
    add_kind_fails_to_kfs(val_options, ValKind::ShipStance, ship_stance);
    add_kind_fails_to_kfs(val_options, ValKind::DroneBay, drone_bay);
    add_kind_fails_to_kfs(val_options, ValKind::LaunchedDroneCount, launched_drone_count);
    add_kind_fails_to_kfs(val_options, ValKind::DroneBandwidthCurrent, drone_bandwidth_current);
    add_kind_fails_to_kfs(val_options, ValKind::DroneBandwidthPotential, drone_bandwidth_potential);
    add_kind_fails_to_kfs(val_options, ValKind::UnlaunchableDroneSlot, unlaunchable_drone_slot);
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableDroneBandwidth,
        unlaunchable_drone_bandwidth,
    );
    add_kind_fails_to_kfs(val_options, ValKind::DroneGroup, drone_group);
    add_kind_fails_to_kfs(val_options, ValKind::FighterBayAll, fighter_bay_all);
    add_kind_fails_to_kfs(val_options, ValKind::FighterBayInbay, fighter_bay_inbay);
    add_kind_fails_to_kfs(val_options, ValKind::LaunchedFighterCount, launched_fighter_count);
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedLightFighterCount,
        launched_light_fighter_count,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedHeavyFighterCount,
        launched_heavy_fighter_count,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedSupportFighterCount,
        launched_support_fighter_count,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedStLightFighterCount,
        launched_st_light_fighter_count,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedStHeavyFighterCount,
        launched_st_heavy_fighter_count,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::LaunchedStSupportFighterCount,
        launched_st_support_fighter_count,
    );
    add_kind_fails_to_kfs(val_options, ValKind::UnlaunchableFighter, unlaunchable_fighter);
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableLightFighter,
        unlaunchable_light_fighter,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableHeavyFighter,
        unlaunchable_heavy_fighter,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableSupportFighter,
        unlaunchable_support_fighter,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableStLightFighter,
        unlaunchable_st_light_fighter,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableStHeavyFighter,
        unlaunchable_st_heavy_fighter,
    );
    add_kind_fails_to_kfs(
        val_options,
        ValKind::UnlaunchableStSupportFighter,
        unlaunchable_st_support_fighter,
    );
    add_kind_fails_to_kfs(val_options, ValKind::FighterSquadSize, fighter_squad_size);
    add_kind_fails_to_kfs(val_options, ValKind::ActivationBlocked, activation_blocked);
    add_kind_fails_to_kfs(val_options, ValKind::EffectStopper, effect_stopper);
    add_kind_fails_to_kfs(val_options, ValKind::CloakingBlocked, cloaking_blocked);
    add_kind_fails_to_kfs(val_options, ValKind::ProjecteeFilter, projectee_filter);
    add_kind_fails_to_kfs(val_options, ValKind::AssistImmunity, assist_immunity);
    add_kind_fails_to_kfs(val_options, ValKind::OffenseImmunity, offense_immunity);
    add_kind_fails_to_kfs(val_options, ValKind::ResistImmunity, resist_immunity);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneFitted, sec_zone_fitted);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneOnline, sec_zone_online);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneActive, sec_zone_active);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneUnonlineable, sec_zone_unonlineable);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneUnactivable, sec_zone_unactivable);
    add_kind_fails_to_kfs(val_options, ValKind::SecZoneEffect, sec_zone_effect);
}

fn add_kind_fails_to_kfs<T>(val_options: &mut ValOptions, kind: ValKind, val_result: &ValResult<T>)
where
    T: ValFailItemIterator,
{
    let Some(fail) = val_result.get_failure() else {
        return;
    };
    let Some(option) = val_options.get_override_mut(kind) else {
        // Validation without override follows the default, which is enabled if it failed
        *val_options = std::mem::take(val_options).with_override(
            kind,
            OptionExt::EnabledExtended(ValEnabled::new().with_kfs(fail.iter_item_ids())),
        );
        return;
    };
    match option {
        OptionExt::EnabledExtended(enabled) => enabled.extend_kfs(fail.iter_item_ids()),
        OptionExt::Enabled => *option = OptionExt::EnabledExtended(ValEnabled::new().with_kfs(fail.iter_item_ids())),
        // Disabled validation is not run, so nothing fails it
        OptionExt::Disabled => (),
    }
}
