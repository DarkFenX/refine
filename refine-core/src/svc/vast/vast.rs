use crate::{
    Count, PValue, SkillLevel, SlotIndex, Value,
    ad::{AItemGrpId, AItemId},
    nd::{
        NEffectBreacherOutputGetter, NEffectDmgOutputGetter, NEffectEcmOutputGetter, NEffectGeneralOutputGetter,
        NEffectMiningOutputGetter,
    },
    rd::{RAttrId, REffectId, REffectLocalOpcSpec, REffectProjOpcSpec, RItemListId},
    svc::{
        AttrSpec, EffectSpec,
        vast::val::{
            EffectSecZoneInfo, ValFighterSquadSizeFighterStored, ValItemKindItemStored, ValModuleStateModuleStored,
            ValSrqSkillStored,
        },
    },
    ud::{UFitId, UItemId},
    util::{RMap, RMapRMap, RMapRMapRMap, RMapRSet, RSet, SDenseDefault},
    val::ValShipKind,
};

/// Vast stands for VAlidation and STats.
#[derive(Clone)]
pub(in crate::svc) struct Vast {
    pub(super) fit_datas: SDenseDefault<UFitId, VastFitData>,
    pub(in crate::svc::vast) not_loaded: RSet<UItemId>,
    // Stats-related - incoming remote reps
    pub(in crate::svc::vast) irr_shield:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) irr_shield_limitable:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) irr_armor:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) irr_armor_limitable:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) irr_hull:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - cap
    pub(in crate::svc::vast) in_cap:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) in_neuts:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - ewar
    pub(in crate::svc::vast) in_ecm:
        RMapRMapRMap<UItemId, UItemId, REffectId, REffectProjOpcSpec<NEffectEcmOutputGetter>>,
}
impl Vast {
    pub(in crate::svc) fn new() -> Self {
        Self {
            fit_datas: SDenseDefault::new(VastFitData::new()),
            not_loaded: RSet::new(),
            irr_shield: RMapRMapRMap::new(),
            irr_shield_limitable: RMapRMapRMap::new(),
            irr_armor: RMapRMapRMap::new(),
            irr_armor_limitable: RMapRMapRMap::new(),
            irr_hull: RMapRMapRMap::new(),
            in_cap: RMapRMapRMap::new(),
            in_neuts: RMapRMapRMap::new(),
            in_ecm: RMapRMapRMap::new(),
        }
    }
    pub(in crate::svc) fn get_fit_data(&self, fit_uid: UFitId) -> &VastFitData {
        self.fit_datas.get(fit_uid)
    }
    pub(in crate::svc::vast) fn get_fit_data_mut(&mut self, fit_uid: UFitId) -> &mut VastFitData {
        self.fit_datas.get_mut(fit_uid)
    }
}

#[derive(Clone)]
pub(in crate::svc) struct VastFitData {
    // Validation-related - resources
    pub(in crate::svc::vast) mods_svcs_online: RSet<UItemId>,
    pub(in crate::svc::vast) rigs_calibration: RMap<UItemId, Value>,
    pub(in crate::svc::vast) drones_volume: RMap<UItemId, PValue>,
    pub(in crate::svc::vast) drones_bandwidth: RMap<UItemId, Value>,
    pub(in crate::svc::vast) drones_online_bandwidth: RMap<UItemId, Value>,
    pub(in crate::svc::vast) fighters_volume: RMap<UItemId, PValue>,
    // Validation-related - slots
    pub(in crate::svc::vast) mods_turret: RSet<UItemId>,
    pub(in crate::svc::vast) mods_launcher: RSet<UItemId>,
    pub(in crate::svc::vast) fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) heavy_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) heavy_fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) light_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) light_fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) support_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) support_fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) st_heavy_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) st_heavy_fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) st_light_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) st_light_fighters_online: RSet<UItemId>,
    pub(in crate::svc::vast) st_support_fighters: RSet<UItemId>,
    pub(in crate::svc::vast) st_support_fighters_online: RSet<UItemId>,
    // Validation-related - slot index
    pub(in crate::svc::vast) slotted_implants: RMapRSet<SlotIndex, UItemId>,
    pub(in crate::svc::vast) slotted_boosters: RMapRSet<SlotIndex, UItemId>,
    pub(in crate::svc::vast) slotted_subsystems: RMapRSet<SlotIndex, UItemId>,
    // Validation-related - restrictions between ship type/attribute and its items
    pub(in crate::svc::vast) ship_limited_items: RSet<UItemId>,
    pub(in crate::svc::vast) ship_limit_mismatches: RSet<UItemId>,
    pub(in crate::svc::vast) rigs_rig_size: RMap<UItemId, Option<Value>>,
    pub(in crate::svc::vast) rig_size_mismatches: RSet<UItemId>,
    pub(in crate::svc::vast) mods_rigs_svcs_vs_ship_kind: RMap<UItemId, ValShipKind>,
    pub(in crate::svc::vast) mods_capital: RMap<UItemId, PValue>,
    pub(in crate::svc::vast) drone_group_limit: Vec<AItemGrpId>,
    pub(in crate::svc::vast) drone_groups: RMap<UItemId, AItemGrpId>,
    // Validation-related - max type/group
    pub(in crate::svc::vast) mods_svcs_max_type_fitted: RMapRMap<AItemId, UItemId, Option<Count>>,
    pub(in crate::svc::vast) mods_svcs_rigs_max_group_fitted: RMapRMap<AItemGrpId, UItemId, bool>,
    pub(in crate::svc::vast) mods_svcs_max_group_online: RMapRMap<AItemGrpId, UItemId, bool>,
    pub(in crate::svc::vast) mods_max_group_active: RMapRMap<AItemGrpId, UItemId, bool>,
    // Validation-related - module-charge restrictions
    pub(in crate::svc::vast) charge_group: RMap<UItemId, UItemId>,
    pub(in crate::svc::vast) charge_size: RMap<UItemId, UItemId>,
    pub(in crate::svc::vast) charge_volume: RMap<UItemId, UItemId>,
    // Validation-related - projection
    pub(in crate::svc::vast) projectee_filter: RMapRMap<EffectSpec, UItemId, RItemListId>,
    pub(in crate::svc::vast) blockable_assistance: RMapRSet<UItemId, EffectSpec>,
    pub(in crate::svc::vast) blockable_offense: RMapRSet<UItemId, EffectSpec>,
    pub(in crate::svc::vast) resist_immunity: RMapRSet<AttrSpec, EffectSpec>,
    pub(in crate::svc::vast) stopped_effects: RMapRSet<EffectSpec, EffectSpec>,
    // Validation-related - skills
    pub(in crate::svc::vast) srqs_skill_item_map: RMapRSet<AItemId, UItemId>,
    pub(in crate::svc::vast) srqs_missing_items: RMap<UItemId, RMap<AItemId, ValSrqSkillStored>>,
    pub(in crate::svc::vast) srqs_missing_skills: RSet<AItemId>,
    pub(in crate::svc::vast) srqs_unlisted_skills: RSet<AItemId>,
    pub(in crate::svc::vast) overload_td_lvl: RMap<UItemId, SkillLevel>,
    // Validation-related - security zone
    pub(in crate::svc::vast) sec_zone_fitted: RSet<UItemId>,
    pub(in crate::svc::vast) sec_zone_fitted_wspace_banned: RSet<UItemId>,
    pub(in crate::svc::vast) sec_zone_online_class: RMap<UItemId, Value>,
    pub(in crate::svc::vast) sec_zone_active: RSet<UItemId>,
    pub(in crate::svc::vast) sec_zone_unonlineable_class: RMap<UItemId, Value>,
    pub(in crate::svc::vast) sec_zone_unactivable: RSet<UItemId>,
    pub(in crate::svc::vast) sec_zone_effect: RMapRMap<UItemId, REffectId, EffectSecZoneInfo>,
    // Validation-related - misc
    pub(in crate::svc::vast) not_loaded_items: RSet<UItemId>,
    pub(in crate::svc::vast) not_loaded_skills: RSet<AItemId>,
    pub(in crate::svc::vast) item_kind_items: RMap<UItemId, ValItemKindItemStored>,
    pub(in crate::svc::vast) item_kind_skills: RMap<AItemId, ValItemKindItemStored>,
    pub(in crate::svc::vast) mods_state: RMap<UItemId, ValModuleStateModuleStored>,
    pub(in crate::svc::vast) mods_active: RSet<UItemId>,
    pub(in crate::svc::vast) mods_active_cloaks: RSet<EffectSpec>,
    pub(in crate::svc::vast) mods_active_block_cloak: RSet<UItemId>,
    pub(in crate::svc::vast) mods_active_block_in_assist: RSet<UItemId>,
    pub(in crate::svc::vast) mods_cap_consumers: RSet<UItemId>,
    pub(in crate::svc::vast) mods_fitted_cloaks: Count,
    pub(in crate::svc::vast) fighter_squad_size: RMap<UItemId, ValFighterSquadSizeFighterStored>,
    pub(in crate::svc::vast) effects_no_charges: RMapRSet<UItemId, REffectId>,
    pub(in crate::svc::vast) effects_duration: RMap<EffectSpec, RAttrId>,
    // Stats-related - damage output
    pub(in crate::svc::vast) dmg_normal: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectDmgOutputGetter>>,
    pub(in crate::svc::vast) dmg_breacher:
        RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectBreacherOutputGetter>>,
    // Stats-related - mining output
    pub(in crate::svc::vast) mining_ore: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectMiningOutputGetter>>,
    pub(in crate::svc::vast) mining_ice: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectMiningOutputGetter>>,
    pub(in crate::svc::vast) mining_gas: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectMiningOutputGetter>>,
    // Stats-related - RR output
    pub(in crate::svc::vast) orr_shield: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) orr_armor: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) orr_hull: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - misc output
    pub(in crate::svc::vast) out_neuts: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) out_cap: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - local active tank
    pub(in crate::svc::vast) lr_shield: RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) lr_shield_limitable:
        RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) lr_armor: RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) lr_armor_limitable:
        RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) lr_hull: RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - cap
    pub(in crate::svc::vast) cap_consumers:
        RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) cap_nosfs: RMapRMap<UItemId, REffectId, REffectProjOpcSpec<NEffectGeneralOutputGetter>>,
    pub(in crate::svc::vast) cap_injects: RMapRMap<UItemId, REffectId, REffectLocalOpcSpec<NEffectGeneralOutputGetter>>,
    // Stats-related - effect-based restrictions
    pub(in crate::svc::vast) effects_weapons_timer: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_cloak: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_warp: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_jump_gate: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_jump_wh: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_jump_drive: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_dock: RSet<EffectSpec>,
    pub(in crate::svc::vast) mod_effects_disallow_tether: RSet<EffectSpec>,
    // Stats-related - misc
    pub(in crate::svc::vast) conduit_enablers: RSet<UItemId>,
    pub(in crate::svc::vast) portal_enablers: RSet<UItemId>,
}
impl VastFitData {
    pub(in crate::svc) fn new() -> Self {
        Self {
            // Validation-related - resources
            mods_svcs_online: RSet::new(),
            rigs_calibration: RMap::new(),
            drones_volume: RMap::new(),
            drones_bandwidth: RMap::new(),
            drones_online_bandwidth: RMap::new(),
            fighters_volume: RMap::new(),
            // Validation-related - slots
            mods_turret: RSet::new(),
            mods_launcher: RSet::new(),
            fighters_online: RSet::new(),
            heavy_fighters: RSet::new(),
            heavy_fighters_online: RSet::new(),
            light_fighters: RSet::new(),
            light_fighters_online: RSet::new(),
            support_fighters: RSet::new(),
            support_fighters_online: RSet::new(),
            st_heavy_fighters: RSet::new(),
            st_heavy_fighters_online: RSet::new(),
            st_light_fighters: RSet::new(),
            st_light_fighters_online: RSet::new(),
            st_support_fighters: RSet::new(),
            st_support_fighters_online: RSet::new(),
            // Validation-related - slot index
            slotted_implants: RMapRSet::new(),
            slotted_boosters: RMapRSet::new(),
            slotted_subsystems: RMapRSet::new(),
            // Validation-related - restrictions between ship type/attribute and its items
            ship_limited_items: RSet::new(),
            ship_limit_mismatches: RSet::new(),
            rigs_rig_size: RMap::new(),
            rig_size_mismatches: RSet::new(),
            mods_rigs_svcs_vs_ship_kind: RMap::new(),
            mods_capital: RMap::new(),
            drone_group_limit: Vec::new(),
            drone_groups: RMap::new(),
            // Validation-related - max type/group
            mods_svcs_max_type_fitted: RMapRMap::new(),
            mods_svcs_rigs_max_group_fitted: RMapRMap::new(),
            mods_svcs_max_group_online: RMapRMap::new(),
            mods_max_group_active: RMapRMap::new(),
            // Validation-related - module-charge restrictions
            charge_group: RMap::new(),
            charge_size: RMap::new(),
            charge_volume: RMap::new(),
            // Validation-related - projection
            projectee_filter: RMapRMap::new(),
            blockable_assistance: RMapRSet::new(),
            blockable_offense: RMapRSet::new(),
            resist_immunity: RMapRSet::new(),
            stopped_effects: RMapRSet::new(),
            // Validation-related - skills
            srqs_skill_item_map: RMapRSet::new(),
            srqs_missing_items: RMap::new(),
            srqs_missing_skills: RSet::new(),
            srqs_unlisted_skills: RSet::new(),
            overload_td_lvl: RMap::new(),
            // Validation-related - security zone
            sec_zone_fitted: RSet::new(),
            sec_zone_fitted_wspace_banned: RSet::new(),
            sec_zone_online_class: RMap::new(),
            sec_zone_active: RSet::new(),
            sec_zone_unonlineable_class: RMap::new(),
            sec_zone_unactivable: RSet::new(),
            sec_zone_effect: RMapRMap::new(),
            // Validation-related - misc
            not_loaded_items: RSet::new(),
            not_loaded_skills: RSet::new(),
            item_kind_items: RMap::new(),
            item_kind_skills: RMap::new(),
            mods_state: RMap::new(),
            mods_active: RSet::new(),
            mods_active_cloaks: RSet::new(),
            mods_active_block_cloak: RSet::new(),
            mods_active_block_in_assist: RSet::new(),
            mods_cap_consumers: RSet::new(),
            mods_fitted_cloaks: Count::ZERO,
            fighter_squad_size: RMap::new(),
            effects_no_charges: RMapRSet::new(),
            effects_duration: RMap::new(),
            // Stats-related - damage output
            dmg_normal: RMapRMap::new(),
            dmg_breacher: RMapRMap::new(),
            // Stats-related - mining output
            mining_ore: RMapRMap::new(),
            mining_ice: RMapRMap::new(),
            mining_gas: RMapRMap::new(),
            // Stats-related - RR output
            orr_shield: RMapRMap::new(),
            orr_armor: RMapRMap::new(),
            orr_hull: RMapRMap::new(),
            // Stats-related - misc output
            out_neuts: RMapRMap::new(),
            cap_nosfs: RMapRMap::new(),
            out_cap: RMapRMap::new(),
            // Stats-related - local active tank
            lr_shield: RMapRMap::new(),
            lr_shield_limitable: RMapRMap::new(),
            lr_armor: RMapRMap::new(),
            lr_armor_limitable: RMapRMap::new(),
            lr_hull: RMapRMap::new(),
            // Stats-related - cap
            cap_consumers: RMapRMap::new(),
            cap_injects: RMapRMap::new(),
            // Stats-related - effect-based restrictions
            effects_weapons_timer: RSet::new(),
            mod_effects_disallow_cloak: RSet::new(),
            mod_effects_disallow_warp: RSet::new(),
            mod_effects_disallow_jump_gate: RSet::new(),
            mod_effects_disallow_jump_wh: RSet::new(),
            mod_effects_disallow_jump_drive: RSet::new(),
            mod_effects_disallow_dock: RSet::new(),
            mod_effects_disallow_tether: RSet::new(),
            // Stats-related - misc
            conduit_enablers: RSet::new(),
            portal_enablers: RSet::new(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{DetectedItemKind, dbg::DebugResult, svc::vast::val::is_skill_level_missing, ud::UData};

    impl Vast {
        pub(in crate::svc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                fit_datas,
                not_loaded,
                irr_shield,
                irr_shield_limitable,
                irr_armor,
                irr_armor_limitable,
                irr_hull,
                in_cap,
                in_neuts,
                in_ecm,
            } = self;
            for (fit_uid, _) in u_data.fits.iter() {
                fit_datas.get(fit_uid).consistency_check(u_data, fit_uid)?;
            }
            for item_uid in not_loaded.iter() {
                item_uid.consistency_check(u_data, false)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - incoming remote reps
            ////////////////////////////////////////////////////////////////////////////////////////
            for (projectee_uid, projector_data) in irr_shield.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            for (projectee_uid, projector_data) in irr_shield_limitable.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            for (projectee_uid, projector_data) in irr_armor.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            for (projectee_uid, projector_data) in irr_armor_limitable.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            for (projectee_uid, projector_data) in irr_hull.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - cap
            ////////////////////////////////////////////////////////////////////////////////////////
            for (projectee_uid, projector_data) in in_cap.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            for (projectee_uid, projector_data) in in_neuts.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - ewar
            ////////////////////////////////////////////////////////////////////////////////////////
            for (projectee_uid, projector_data) in in_ecm.iter() {
                // Projectees are not guaranteed to be loaded
                projectee_uid.consistency_check(u_data, false)?;
                for (projector_uid, projector_data) in projector_data.iter() {
                    projector_uid.consistency_check(u_data, true)?;
                    for (effect_rid, ospec) in projector_data.iter() {
                        effect_rid.consistency_check(u_data)?;
                        ospec.consistency_check(u_data)?;
                    }
                }
            }
            Ok(())
        }
    }

    impl VastFitData {
        pub(in crate::svc) fn consistency_check(&self, u_data: &UData, fit_uid: UFitId) -> DebugResult {
            let Self {
                mods_svcs_online,
                rigs_calibration,
                drones_volume,
                drones_bandwidth,
                drones_online_bandwidth,
                fighters_volume,
                mods_turret,
                mods_launcher,
                fighters_online,
                heavy_fighters,
                heavy_fighters_online,
                light_fighters,
                light_fighters_online,
                support_fighters,
                support_fighters_online,
                st_heavy_fighters,
                st_heavy_fighters_online,
                st_light_fighters,
                st_light_fighters_online,
                st_support_fighters,
                st_support_fighters_online,
                slotted_implants,
                slotted_boosters,
                slotted_subsystems,
                ship_limited_items,
                ship_limit_mismatches,
                rigs_rig_size,
                rig_size_mismatches,
                mods_rigs_svcs_vs_ship_kind,
                mods_capital,
                drone_groups,
                mods_svcs_max_type_fitted,
                mods_svcs_rigs_max_group_fitted,
                mods_svcs_max_group_online,
                mods_max_group_active,
                charge_group,
                charge_size,
                charge_volume,
                projectee_filter,
                blockable_assistance,
                blockable_offense,
                resist_immunity,
                stopped_effects,
                srqs_skill_item_map,
                srqs_missing_items,
                srqs_missing_skills,
                srqs_unlisted_skills,
                overload_td_lvl,
                sec_zone_fitted,
                sec_zone_fitted_wspace_banned,
                sec_zone_online_class,
                sec_zone_active,
                sec_zone_unonlineable_class,
                sec_zone_unactivable,
                sec_zone_effect,
                not_loaded_items,
                not_loaded_skills,
                item_kind_items,
                item_kind_skills,
                mods_state,
                mods_active,
                mods_active_cloaks,
                mods_active_block_cloak,
                mods_active_block_in_assist,
                mods_cap_consumers,
                mods_fitted_cloaks,
                fighter_squad_size,
                effects_no_charges,
                effects_duration,
                dmg_normal,
                dmg_breacher,
                mining_ore,
                mining_ice,
                mining_gas,
                orr_shield,
                orr_armor,
                orr_hull,
                out_neuts,
                out_cap,
                lr_shield,
                lr_shield_limitable,
                lr_armor,
                lr_armor_limitable,
                lr_hull,
                cap_consumers,
                cap_nosfs,
                cap_injects,
                effects_weapons_timer,
                mod_effects_disallow_cloak,
                mod_effects_disallow_warp,
                mod_effects_disallow_jump_gate,
                mod_effects_disallow_jump_wh,
                mod_effects_disallow_jump_drive,
                mod_effects_disallow_dock,
                mod_effects_disallow_tether,
                conduit_enablers,
                portal_enablers,
                // Holds item group IDs only
                drone_group_limit: _,
            } = self;
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - resources
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in mods_svcs_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, val) in rigs_calibration.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for (item_uid, val) in drones_volume.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for (item_uid, val) in drones_bandwidth.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for (item_uid, val) in drones_online_bandwidth.iter() {
                // Holds not loaded drones as well
                item_uid.consistency_check(u_data, false)?;
                val.consistency_check()?;
            }
            for (item_uid, val) in fighters_volume.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - slots
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in mods_turret.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in mods_launcher.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in fighters_online.iter() {
                // Holds not loaded fighters as well
                item_uid.consistency_check(u_data, false)?;
            }
            for item_uid in heavy_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in heavy_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in light_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in light_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in support_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in support_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_heavy_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_heavy_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_light_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_light_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_support_fighters.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in st_support_fighters_online.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - slot index
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uids in slotted_implants.values() {
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_uids in slotted_boosters.values() {
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_uids in slotted_subsystems.values() {
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - restrictions between ship type/attribute and its items
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in ship_limited_items.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in ship_limit_mismatches.iter() {
                item_uid.consistency_check(u_data, true)?;
                if !ship_limited_items.contains(item_uid) {
                    return Err(Default::default());
                }
            }
            for (item_uid, val) in rigs_rig_size.iter() {
                // This container can store info about non-loaded rigs
                item_uid.consistency_check(u_data, false)?;
                if let Some(val) = val {
                    val.consistency_check()?;
                }
            }
            for item_uid in rig_size_mismatches.iter() {
                item_uid.consistency_check(u_data, true)?;
                if !rigs_rig_size.contains_key(item_uid) {
                    return Err(Default::default());
                }
            }
            for item_uid in mods_rigs_svcs_vs_ship_kind.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, val) in mods_capital.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for item_uid in drone_groups.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - max type/group
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_data in mods_svcs_max_type_fitted.values() {
                for item_uid in item_data.keys() {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_data in mods_svcs_rigs_max_group_fitted.values() {
                for item_uid in item_data.keys() {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_data in mods_svcs_max_group_online.values() {
                for item_uid in item_data.keys() {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_data in mods_max_group_active.values() {
                for item_uid in item_data.keys() {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - module-charge restrictions
            ////////////////////////////////////////////////////////////////////////////////////////
            for (charge_uid, cont_uid) in charge_group.iter() {
                cont_uid.consistency_check(u_data, true)?;
                charge_uid.consistency_check(u_data, true)?;
            }
            for (charge_uid, cont_uid) in charge_size.iter() {
                cont_uid.consistency_check(u_data, true)?;
                charge_uid.consistency_check(u_data, true)?;
            }
            for (charge_uid, cont_uid) in charge_volume.iter() {
                cont_uid.consistency_check(u_data, true)?;
                charge_uid.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - projection
            ////////////////////////////////////////////////////////////////////////////////////////
            for (projector_espec, projectee_uids) in projectee_filter.iter() {
                projector_espec.consistency_check(u_data, true)?;
                for projectee_uid in projectee_uids.keys() {
                    // Target is not guaranteed to be loaded
                    projectee_uid.consistency_check(u_data, false)?;
                }
            }
            for (projectee_uid, projector_especs) in blockable_assistance.iter() {
                // There is no logic which ensures that projection target is loaded
                projectee_uid.consistency_check(u_data, false)?;
                for projector_espec in projector_especs {
                    projector_espec.consistency_check(u_data, true)?;
                }
            }
            for (projectee_uid, projector_especs) in blockable_offense.iter() {
                // There is no logic which ensures that projection target is loaded
                projectee_uid.consistency_check(u_data, false)?;
                for projector_espec in projector_especs {
                    projector_espec.consistency_check(u_data, true)?;
                }
            }
            for (projectee_aspec, projector_especs) in resist_immunity.iter() {
                // There is no logic which ensures that projection target is loaded
                projectee_aspec.consistency_check(u_data, false)?;
                for projector_espec in projector_especs {
                    projector_espec.consistency_check(u_data, true)?;
                }
            }
            for (stopped_espec, stopper_especs) in stopped_effects.iter() {
                // There is no logic which ensures that projection target is loaded
                stopped_espec.consistency_check(u_data, false)?;
                for stopper_espec in stopper_especs {
                    stopper_espec.consistency_check(u_data, true)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - skills
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uids in srqs_skill_item_map.values() {
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for item_uid in srqs_missing_items.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in overload_td_lvl.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - security zone
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in sec_zone_fitted.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in sec_zone_fitted_wspace_banned.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, val) in sec_zone_online_class.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for item_uid in sec_zone_active.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, val) in sec_zone_unonlineable_class.iter() {
                item_uid.consistency_check(u_data, true)?;
                val.consistency_check()?;
            }
            for item_uid in sec_zone_unactivable.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, item_data) in sec_zone_effect.iter() {
                item_uid.consistency_check(u_data, true)?;
                for effect_rid in item_data.keys() {
                    effect_rid.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - misc
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in not_loaded_items.iter() {
                item_uid.consistency_check(u_data, false)?;
            }
            for item_uid in item_kind_items.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in mods_state.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in mods_active.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for espec in mods_active_cloaks.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mods_active_block_cloak.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mods_active_block_in_assist.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for item_uid in mods_cap_consumers.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            // Check cloak count
            let mut cloak_count = Count::ZERO;
            for module_uid in u_data.fits.get(fit_uid).iter_module_uids() {
                if let Some(module_rib) = u_data.items.get(module_uid).get_r_item_base()
                    && module_rib.is_cloak
                {
                    cloak_count += Count::ONE;
                }
            }
            if *mods_fitted_cloaks != cloak_count {
                return Err(Default::default());
            }
            for item_uid in fighter_squad_size.keys() {
                item_uid.consistency_check(u_data, true)?;
            }
            for (item_uid, effect_rids) in effects_no_charges.iter() {
                item_uid.consistency_check(u_data, true)?;
                for effect_rid in effect_rids {
                    effect_rid.consistency_check(u_data)?;
                }
            }
            for espec in effects_duration.keys() {
                espec.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Validation-related - separate skill support section
            ////////////////////////////////////////////////////////////////////////////////////////
            let fit_skills = &u_data.fits.get(fit_uid).skills;
            for type_aid in not_loaded_skills
                .iter()
                .chain(item_kind_skills.keys())
                .chain(srqs_missing_skills.iter())
                .chain(srqs_unlisted_skills.iter())
            {
                if !fit_skills.contains_type_id(type_aid) {
                    return Err(Default::default());
                }
            }
            for type_aid in fit_skills.type_ids() {
                let item = u_data.get_rd().get_item_by_aid(&type_aid);
                if not_loaded_skills.contains(&type_aid) != item.is_none() {
                    return Err(Default::default());
                }
                let is_skill = item.is_none_or(|v| v.base.detected_kind == Some(DetectedItemKind::Skill));
                if item_kind_skills.contains_key(&type_aid) == is_skill {
                    return Err(Default::default());
                }
                let unlisted = item.is_some_and(|v| !v.base.srqs.is_empty()) && !is_skill;
                if srqs_unlisted_skills.contains(&type_aid) != unlisted {
                    return Err(Default::default());
                }
                let srqs_failed = item.is_some_and(|v| {
                    v.base.srqs.iter().any(|(srq_aid, &required_lvl)| {
                        is_skill_level_missing(fit_skills.get(srq_aid).map(|v| v.level), required_lvl)
                    })
                });
                if srqs_missing_skills.contains(&type_aid) != srqs_failed {
                    return Err(Default::default());
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - damage output
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in dmg_normal.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in dmg_breacher.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - mining output
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in mining_ore.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in mining_ice.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in mining_gas.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - RR output
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in orr_shield.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in orr_armor.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in orr_hull.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - misc output
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in out_neuts.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in out_cap.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - local active tank
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in lr_shield.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in lr_shield_limitable.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in lr_armor.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in lr_armor_limitable.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in lr_hull.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - cap
            ////////////////////////////////////////////////////////////////////////////////////////
            for (item_uid, item_data) in cap_consumers.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in cap_nosfs.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            for (item_uid, item_data) in cap_injects.iter() {
                item_uid.consistency_check(u_data, true)?;
                for (effect_rid, ospec) in item_data.iter() {
                    effect_rid.consistency_check(u_data)?;
                    ospec.consistency_check(u_data)?;
                }
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - effect-based restrictions
            ////////////////////////////////////////////////////////////////////////////////////////
            for espec in effects_weapons_timer.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_cloak.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_warp.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_jump_gate.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_jump_wh.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_jump_drive.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_dock.iter() {
                espec.consistency_check(u_data, true)?;
            }
            for espec in mod_effects_disallow_tether.iter() {
                espec.consistency_check(u_data, true)?;
            }
            ////////////////////////////////////////////////////////////////////////////////////////
            // Stats-related - misc
            ////////////////////////////////////////////////////////////////////////////////////////
            for item_uid in conduit_enablers.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            for item_uid in portal_enablers.iter() {
                item_uid.consistency_check(u_data, true)?;
            }
            Ok(())
        }
    }
}
