use super::getters::{
    activation_blocks::{get_activation_blocks_cloak, get_activation_blocks_in_assist},
    attr_val::{
        get_calibration_use, get_capacity, get_charge_rate, get_charge_size, get_fighter_refuel_duration,
        get_max_fighter_count, get_online_max_sec_class, get_radius, get_rig_size, get_volume,
    },
    cycling::{get_has_optional_reload, get_has_rearm, get_has_spool},
    effect_immunity::get_disallow_vs_ew_immune_tgt,
    fighter_kind::{
        get_heavy_fighter_flag, get_light_fighter_flag, get_st_heavy_fighter_flag, get_st_light_fighter_flag,
        get_st_support_fighter_flag, get_support_fighter_flag,
    },
    has_effect::{has_launcher_effect, has_online_effect, has_turret_effect},
    kind::detect_item_kind,
    mobility::{get_enables_conduit, get_enables_portal_from_attrs, get_jump_fuel_type_id},
    sec_zone::is_sec_zone_limitable,
    ship_kind::{get_item_ship_kind, get_ship_kind},
    slot_index::{get_booster_slot, get_implant_slot, get_subsystem_slot},
};
use crate::{
    Count, CountNz, DetectedItemKind, PValue, SkillLevel, SlotIndex, Value,
    ad::{AAbilId, AAttrId, AEffectId, AItem, AItemCatId, AItemGrpId, AItemId, AItemListId},
    rd::{
        RAffecteeMask, RAttrConsts, RAttrId, RChargeListId, REffect, REffectConsts, REffectId, RItemBaseEffectData,
        RItemChargeLimit, RItemEffectListId, RItemEffectOptions, RItemEffectsPregenId, RItemListId, RItemShipLimit,
        RShipDroneLimit, RShipKind, RSkill, RState,
    },
    util::{PDense, RMap},
};

/// Item base data - the data which does not depend on anything outside the item itself.
///
/// The distinction with flex data is important when mutated items come into play. Mutated items can
/// combine  attributes from multiple items. For mutated items, base data stores only data derived
/// from mutated item type itself; any changes from base item are not considered.
pub(crate) struct RItemBase {
    // Raw data
    pub(crate) aid: AItemId,
    pub(crate) grp_id: AItemGrpId,
    pub(crate) cat_id: AItemCatId,
    pub(crate) effect_rids: Box<[REffectId]>, // Sorted by adapted ID
    // Item-specific effect data, only stored if differs to default
    pub(crate) effect_datas: RMap<REffectId, RItemBaseEffectData>,
    pub(crate) defeff_rid: Option<REffectId>,
    pub(crate) abil_ids: Box<[AAbilId]>,
    pub(crate) srqs: RMap<AItemId, SkillLevel>,
    // Derived data - affectee mask
    pub(crate) affectee_mask: RAffecteeMask,
    // Derived data - item type flags
    pub(crate) is_cloak: bool,
    pub(crate) is_ice_harvester: bool,
    // Derived data - effect flags
    pub(crate) has_online_effect: bool,
    pub(crate) takes_turret_hardpoint: bool,
    pub(crate) takes_launcher_hardpoint: bool,
    pub(crate) has_spool: bool,
    pub(crate) has_optional_reload: bool,
    pub(crate) has_rearm: bool,
    // Derived data - max group/type validation data. Items of this type count towards appropriate
    // limit of their group/type; which of the items are limited is defined by their flex data
    pub(crate) val_fitted_group_tracked: bool,
    pub(crate) val_online_group_tracked: bool,
    pub(crate) val_active_group_tracked: bool,
    pub(crate) val_fitted_type_tracked: bool,
    // Derived data - buff item list IDs. Those are intentionally vectors: they are used for
    // iteration, and for membership checks. For cases where it matters (e.g. non-ship items) those
    // do not have more than a couple of entries, so are faster than sets.
    pub(crate) proj_buff_item_list_rids: Box<[RItemListId]>,
    pub(crate) fleet_buff_item_list_rids: Box<[RItemListId]>,
    // Derived data - misc
    pub(crate) max_state: RState,
    pub(crate) cap_use_attr_rids: Box<[RAttrId]>,
    pub(crate) ship_kind: Option<RShipKind>,
    pub(crate) disallowed_in_wspace: bool,
    // Derived data - base item attribute values, cast to necessary type
    pub(crate) volume: PValue,
    pub(crate) capacity: PValue,
    pub(crate) radius: PValue,
    pub(crate) calibration_use: Option<Value>,
    /// On-rig and on-ship attribute
    pub(crate) rig_size: Option<Value>,
    /// On-module and on-charge attribute
    pub(crate) charge_size: Option<Value>,
    pub(crate) charge_rate: Count,
    pub(crate) max_fighter_count: CountNz,
    pub(crate) fighter_refuel_duration: PValue,
    // Derived data - fighter kind flags
    pub(crate) is_heavy_fighter: bool,
    pub(crate) is_light_fighter: bool,
    pub(crate) is_support_fighter: bool,
    pub(crate) is_st_heavy_fighter: bool,
    pub(crate) is_st_light_fighter: bool,
    pub(crate) is_st_support_fighter: bool,
    // Derived data - mobility
    pub(crate) jump_fuel_item_aid: Option<AItemId>,
    pub(crate) enables_conduit: bool,
    /// Used by ansiblex service (which comes from adapted data) and modules (from attributes)
    pub(crate) enables_portal: bool,
    // Derived data - slot index this item takes
    pub(crate) implant_slot: Option<SlotIndex>,
    pub(crate) booster_slot: Option<SlotIndex>,
    pub(crate) subsystem_slot: Option<SlotIndex>,
    // Derived data - various aggregated limits
    /// Items can be fit to those ships
    pub(crate) ship_limit: Option<RItemShipLimit>,
    /// Items can load those charges
    pub(crate) charge_limit: RItemChargeLimit,
    /// Ship can use those drones
    pub(crate) drone_limit: Option<RShipDroneLimit>,
    // Derived data - self-limits
    /// If item can be sec zone limited altogether
    pub(crate) sec_zone_limitable: bool,
    /// 2 hisec, 1 lowsec, 0 the rest
    pub(crate) online_max_sec_class: Option<Value>,
    pub(crate) disallow_vs_ew_immune_tgt: bool,
    // Derived data - ship limits
    pub(crate) activation_blocks_cloak: bool,
    pub(crate) activation_blocks_in_assist: bool,
    // Derived data - item kinds
    pub(crate) detected_kind: Option<DetectedItemKind>,
    /// Which ship type this item fits to
    pub(crate) item_ship_kind: Option<RShipKind>,
    // Derived data - fields filled by external entities
    pub(in crate::rd::data) effects_pregen_ids: [RItemEffectsPregenId; RItemEffectOptions::ALL.len()],
    pub(in crate::rd::data) effect_list_id: RItemEffectListId,
    pub(crate) skill: Option<Box<RSkill>>, // Only item types detected as skills have it
    // Eligibility to be a charge depends on parent's capacity, charge size charge (group) limit,
    // all of which reside on base item, thus charge list reference also is stored here
    pub(in crate::rd::data) charge_list_id: Option<RChargeListId>,
}

impl RItemBase {
    pub(crate) fn get_effect_data(&self, effect_rid: REffectId) -> &RItemBaseEffectData {
        self.effect_datas
            .get(&effect_rid)
            .unwrap_or(&RItemBaseEffectData::DEFAULT)
    }
    pub(crate) fn get_effects_pregen_id(&self, effect_options: RItemEffectOptions) -> RItemEffectsPregenId {
        self.effects_pregen_ids[effect_options.index()]
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RItemBase {
    pub(in crate::rd::data::item) fn from_a_item(a_item: &AItem) -> Self {
        let AItem {
            id,
            grp_id,
            cat_id,
            abil_ids,
            srqs,
            max_state,
            val_fitted_group_tracked,
            val_online_group_tracked,
            val_active_group_tracked,
            val_fitted_type_tracked,
            is_cloak,
            is_ice_harvester,
            disallowed_in_wspace,
            enables_portal,
            // Defines where runtime data keeps the item type: dynamic ones only as mutated items
            is_dynamic: _,
            // Converted into item flex data
            attrs: _,
            // Converted when runtime data is filled, since they refer to other entities
            effects: _,
            defeff_id: _,
            proj_buff_item_list_ids: _,
            fleet_buff_item_list_ids: _,
        } = a_item;
        Self {
            aid: *id,
            grp_id: *grp_id,
            cat_id: *cat_id,
            abil_ids: abil_ids.iter().copied().collect(),
            srqs: srqs
                .iter()
                .map(|a_skill_req| (a_skill_req.id, SkillLevel::from_a_skill_level(a_skill_req.level)))
                .collect(),
            affectee_mask: RAffecteeMask::from_item(*grp_id, srqs.iter().map(|a_skill_req| a_skill_req.id)),
            is_cloak: *is_cloak,
            is_ice_harvester: *is_ice_harvester,
            enables_portal: *enables_portal,
            val_fitted_group_tracked: *val_fitted_group_tracked,
            val_online_group_tracked: *val_online_group_tracked,
            val_active_group_tracked: *val_active_group_tracked,
            val_fitted_type_tracked: *val_fitted_type_tracked,
            max_state: RState::from_a_state(*max_state),
            disallowed_in_wspace: *disallowed_in_wspace,
            // Fields which depend on data not available on adapted item
            effect_rids: Default::default(),
            effect_datas: Default::default(),
            defeff_rid: Default::default(),
            has_online_effect: Default::default(),
            takes_turret_hardpoint: Default::default(),
            takes_launcher_hardpoint: Default::default(),
            has_spool: Default::default(),
            has_optional_reload: Default::default(),
            has_rearm: Default::default(),
            proj_buff_item_list_rids: Default::default(),
            fleet_buff_item_list_rids: Default::default(),
            cap_use_attr_rids: Default::default(),
            ship_kind: Default::default(),
            // Same, but also rely on attributes
            volume: Default::default(),
            capacity: Default::default(),
            radius: Default::default(),
            calibration_use: Default::default(),
            rig_size: Default::default(),
            charge_size: Default::default(),
            charge_rate: Default::default(),
            max_fighter_count: Default::default(),
            fighter_refuel_duration: Default::default(),
            is_heavy_fighter: Default::default(),
            is_light_fighter: Default::default(),
            is_support_fighter: Default::default(),
            is_st_heavy_fighter: Default::default(),
            is_st_light_fighter: Default::default(),
            is_st_support_fighter: Default::default(),
            jump_fuel_item_aid: Default::default(),
            enables_conduit: Default::default(),
            implant_slot: Default::default(),
            booster_slot: Default::default(),
            subsystem_slot: Default::default(),
            ship_limit: Default::default(),
            charge_limit: Default::default(),
            drone_limit: Default::default(),
            sec_zone_limitable: Default::default(),
            online_max_sec_class: Default::default(),
            disallow_vs_ew_immune_tgt: Default::default(),
            activation_blocks_cloak: Default::default(),
            activation_blocks_in_assist: Default::default(),
            detected_kind: Default::default(),
            item_ship_kind: Default::default(),
            // Filled by external entities
            effects_pregen_ids: Default::default(),
            effect_list_id: Default::default(),
            skill: Default::default(),
            charge_list_id: Default::default(),
        }
    }
    pub(in crate::rd::data::item) fn fill_runtime_basic(
        &mut self,
        a_items: &RMap<AItemId, AItem>,
        item_list_aid_rid_map: &RMap<AItemListId, RItemListId>,
        effect_aid_rid_map: &RMap<AEffectId, REffectId>,
        r_effects: &PDense<REffectId, REffect>,
    ) {
        let a_item = a_items.get(&self.aid).unwrap();
        let mut effect_rids = Vec::with_capacity(a_item.effects.iter().len());
        for a_item_effect in a_item.effects.iter() {
            let Some(&effect_rid) = effect_aid_rid_map.get(&a_item_effect.id) else {
                continue;
            };
            // Effect-specific data will be filled later, nothing in this method depends on it
            effect_rids.push(effect_rid);
        }
        // Effects are resolved in this order; sorting by adapted effect ID keeps it independent of
        // hashing, i.e. the same across data loads
        effect_rids.sort_unstable_by_key(|&effect_rid| r_effects.get(effect_rid).unwrap().aid);
        self.effect_rids = effect_rids.into_boxed_slice();
        self.defeff_rid = a_item
            .defeff_id
            .and_then(|defeff_aid| effect_aid_rid_map.get(&defeff_aid).copied());
        self.has_online_effect = has_online_effect(&self.effect_rids, effect_aid_rid_map);
        self.takes_turret_hardpoint = has_turret_effect(&self.effect_rids, effect_aid_rid_map);
        self.takes_launcher_hardpoint = has_launcher_effect(&self.effect_rids, effect_aid_rid_map);
        self.has_spool = get_has_spool(&self.effect_rids, r_effects);
        self.proj_buff_item_list_rids = a_item
            .proj_buff_item_list_ids
            .iter()
            .filter_map(|item_list_aid| item_list_aid_rid_map.get(item_list_aid).copied())
            .collect();
        self.fleet_buff_item_list_rids = a_item
            .fleet_buff_item_list_ids
            .iter()
            .filter_map(|item_list_aid| item_list_aid_rid_map.get(item_list_aid).copied())
            .collect();
        self.cap_use_attr_rids = self
            .effect_rids
            .iter()
            .filter_map(|&effect_rid| r_effects.get(effect_rid).unwrap().discharge_attr_rid)
            .collect();
        self.ship_kind = get_ship_kind(self.cat_id, &self.srqs);
    }
    pub(in crate::rd::data::item) fn fill_runtime_extended(
        &mut self,
        a_items: &RMap<AItemId, AItem>,
        item_list_aid_rid_map: &RMap<AItemListId, RItemListId>,
        attr_aid_rid_map: &RMap<AAttrId, RAttrId>,
        r_item_attrs: &RMap<RAttrId, Value>,
        r_effects: &PDense<REffectId, REffect>,
        attr_consts: &RAttrConsts,
        effect_consts: &REffectConsts,
    ) {
        // Item-specific effect data
        for &effect_rid in self.effect_rids.iter() {
            let r_effect = r_effects.get(effect_rid).unwrap();
            let a_item = a_items.get(&self.aid).unwrap();
            let a_item_effect = a_item.effects.get(&r_effect.aid).unwrap();
            let mut r_effect_data = RItemBaseEffectData::DEFAULT;
            r_effect_data.fill_from_a_effect_data(
                r_effect,
                &a_item_effect.data,
                r_item_attrs,
                attr_aid_rid_map,
                item_list_aid_rid_map,
            );
            if !r_effect_data.is_default() {
                self.effect_datas.insert(effect_rid, r_effect_data);
            }
        }
        // Base item attribute values
        self.volume = get_volume(r_item_attrs, attr_consts);
        self.capacity = get_capacity(r_item_attrs, attr_consts);
        self.radius = get_radius(r_item_attrs, attr_consts);
        self.calibration_use = get_calibration_use(r_item_attrs, attr_consts);
        self.rig_size = get_rig_size(r_item_attrs, attr_consts);
        self.charge_size = get_charge_size(r_item_attrs, attr_consts);
        self.charge_rate = get_charge_rate(r_item_attrs, attr_consts);
        self.max_fighter_count = get_max_fighter_count(r_item_attrs, attr_consts);
        self.fighter_refuel_duration = get_fighter_refuel_duration(r_item_attrs, attr_consts);
        // Mobility
        self.jump_fuel_item_aid = get_jump_fuel_type_id(r_item_attrs, attr_consts);
        self.enables_conduit = get_enables_conduit(r_item_attrs, attr_consts);
        self.enables_portal = self.enables_portal || get_enables_portal_from_attrs(r_item_attrs, attr_consts);
        // Fighter kind flags
        self.is_heavy_fighter = get_heavy_fighter_flag(r_item_attrs, attr_consts);
        self.is_light_fighter = get_light_fighter_flag(r_item_attrs, attr_consts);
        self.is_support_fighter = get_support_fighter_flag(r_item_attrs, attr_consts);
        self.is_st_heavy_fighter = get_st_heavy_fighter_flag(r_item_attrs, attr_consts);
        self.is_st_light_fighter = get_st_light_fighter_flag(r_item_attrs, attr_consts);
        self.is_st_support_fighter = get_st_support_fighter_flag(r_item_attrs, attr_consts);
        // Slot index this item takes
        self.implant_slot = get_implant_slot(r_item_attrs, attr_consts);
        self.booster_slot = get_booster_slot(r_item_attrs, attr_consts);
        self.subsystem_slot = get_subsystem_slot(r_item_attrs, attr_consts);
        // Various aggregated limits
        self.ship_limit = RItemShipLimit::try_make(self.aid, r_item_attrs, attr_consts);
        self.charge_limit = RItemChargeLimit::make(r_item_attrs, attr_consts);
        self.drone_limit = RShipDroneLimit::try_make(r_item_attrs, attr_consts);
        // Self-limits
        self.sec_zone_limitable = is_sec_zone_limitable(r_item_attrs, attr_consts);
        self.online_max_sec_class = get_online_max_sec_class(r_item_attrs, attr_consts);
        self.disallow_vs_ew_immune_tgt = get_disallow_vs_ew_immune_tgt(r_item_attrs, attr_consts);
        // Ship limits
        self.activation_blocks_cloak = get_activation_blocks_cloak(r_item_attrs, attr_consts);
        self.activation_blocks_in_assist = get_activation_blocks_in_assist(r_item_attrs, attr_consts);
        // Item kinds
        self.detected_kind = detect_item_kind(
            self.grp_id,
            self.cat_id,
            r_item_attrs,
            &self.effect_rids,
            attr_consts,
            effect_consts,
        );
        self.item_ship_kind = get_item_ship_kind(self.cat_id, r_item_attrs, attr_consts);
        // Effect flags which rely on attributes or item-specific effect data
        self.has_optional_reload = get_has_optional_reload(self.capacity, &self.effect_rids, r_effects);
        self.has_rearm = get_has_rearm(&self.effect_datas, r_effects);
    }
}
