use std::sync::Arc;

use itertools::Itertools;

use crate::{
    DetectedItemKind, SkillLevel,
    ad::{
        AAbilId, AAbils, AAttrId, AAttrs, ABuffId, ABuffs, AData, AEffectId, AEffects, AItemGrpId, AItemId,
        AItemListId, AItemLists, AItems, AMutas,
    },
    rd::{
        AttrCountError, RAbil, RAttr, RAttrConsts, RAttrId, RBuff, RBuffId, RChargeListId, REffect, REffectConsts,
        REffectId, RItem, RItemBase, RItemEffectListId, RItemEffectsPregenEntry, RItemEffectsPregenId, RItemList,
        RItemListId, RMuta, RMutasPregen,
        data::{
            effect_resist_transfer::fill_effect_remote_resists, item_effects_pregen::RItemsEffectsPregen,
            rmod_template_affectors::RLocalRmtAffectors,
        },
    },
    svc::{
        calc::RawModTemplates,
        vast::{is_charge_group_mismatch, is_charge_size_mismatch, is_charge_volume_mismatch},
    },
    util::{DenseId, PDense, RMap},
};

pub(crate) type RcItem = Arc<RItem>;
pub(crate) type RcMuta = Arc<RMuta>;

pub(crate) struct RData {
    items: RMap<AItemId, RcItem>,
    item_effects_pregen: RItemsEffectsPregen,
    item_lists: PDense<RItemListId, RItemList>,
    attrs: PDense<RAttrId, RAttr>,
    attr_aid_rid_map: RMap<AAttrId, RAttrId>,
    attr_consts: RAttrConsts,
    effects: PDense<REffectId, REffect>,
    effect_aid_rid_map: RMap<AEffectId, REffectId>,
    effect_consts: REffectConsts,
    buffs: PDense<RBuffId, RBuff>,
    buff_aid_rid_map: RMap<ABuffId, RBuffId>,
    mutas: RMap<AItemId, RcMuta>,
    muta_pregen: RMutasPregen,
    abils: RMap<AAbilId, RAbil>,
    rmod_templates: RawModTemplates,
    rmod_template_affectors: RLocalRmtAffectors,
    // Extra data stored directly on RData for ease of access / optimization purposes
    rsh_duration_attr_rid: Option<RAttrId>,
    rah_duration_attr_rid: Option<RAttrId>,
    charge_lists: PDense<RChargeListId, Box<[AItemId]>>,
    ship_stances: RMap<AItemId, Box<[AItemId]>>,
    ship_subsystems: RMap<AItemId, Box<[AItemId]>>,
    skill_srq_rev_map: RMap<AItemId, Box<[(AItemId, SkillLevel)]>>,
}
impl RData {
    // Item methods
    pub(crate) fn get_item_by_aid(&self, item_aid: &AItemId) -> Option<&RcItem> {
        self.items.get(item_aid)
    }
    pub(crate) fn iter_items(&self) -> impl ExactSizeIterator<Item = &RcItem> {
        self.items.values()
    }
    pub(crate) fn get_item_effects_pregen_entry(
        &self,
        effects_pregen_id: RItemEffectsPregenId,
    ) -> &RItemEffectsPregenEntry {
        self.item_effects_pregen.get(effects_pregen_id)
    }
    // Item list methods
    pub(crate) fn get_item_list_by_rid(&self, item_list_rid: RItemListId) -> &RItemList {
        self.item_lists.get(item_list_rid).unwrap()
    }
    // Attr methods
    pub(crate) fn get_attrs(&self) -> &PDense<RAttrId, RAttr> {
        &self.attrs
    }
    pub(crate) fn get_attr_by_rid(&self, attr_rid: RAttrId) -> &RAttr {
        self.attrs.get(attr_rid).unwrap()
    }
    pub(crate) fn get_attr_rid_by_aid(&self, attr_aid: &AAttrId) -> Option<RAttrId> {
        self.attr_aid_rid_map.get(attr_aid).copied()
    }
    pub(crate) fn get_attr_consts(&self) -> &RAttrConsts {
        &self.attr_consts
    }
    // Attr methods
    pub(crate) fn get_effect_by_rid(&self, effect_rid: REffectId) -> &REffect {
        self.effects.get(effect_rid).unwrap()
    }
    pub(crate) fn get_effect_rid_by_aid(&self, effect_aid: &AEffectId) -> Option<REffectId> {
        self.effect_aid_rid_map.get(effect_aid).copied()
    }
    pub(crate) fn get_effect_consts(&self) -> &REffectConsts {
        &self.effect_consts
    }
    pub(crate) fn get_rmod_templates(&self) -> &RawModTemplates {
        &self.rmod_templates
    }
    // Buff methods
    pub(crate) fn get_buff_by_rid(&self, buff_rid: RBuffId) -> &RBuff {
        self.buffs.get(buff_rid).unwrap()
    }
    pub(crate) fn get_buff_by_aid(&self, buff_aid: &ABuffId) -> Option<&RBuff> {
        let buff_rid = *self.buff_aid_rid_map.get(buff_aid)?;
        Some(self.get_buff_by_rid(buff_rid))
    }
    // Mutator methods
    pub(crate) fn get_mutator_by_aid(&self, item_aid: &AItemId) -> Option<&RcMuta> {
        self.mutas.get(item_aid)
    }
    // Ability methods
    pub(crate) fn get_ability_by_aid(&self, ability_aid: &AAbilId) -> Option<&RAbil> {
        self.abils.get(ability_aid)
    }
    // Extra data getters
    pub(crate) fn get_rsh_duration_attr_rid(&self) -> Option<RAttrId> {
        self.rsh_duration_attr_rid
    }
    pub(crate) fn get_rah_duration_attr_rid(&self) -> Option<RAttrId> {
        self.rah_duration_attr_rid
    }
    pub(crate) fn get_muta_pregen(&self) -> &RMutasPregen {
        &self.muta_pregen
    }
    pub(crate) fn get_local_rmt_affector_effects(&self, item_base: &RItemBase, attr_rid: RAttrId) -> &[REffectId] {
        self.rmod_template_affectors.get(item_base, attr_rid)
    }
    pub(crate) fn get_item_charge_aids(&self, item_rib: &RItemBase) -> &[AItemId] {
        match item_rib.charge_list_id {
            Some(charge_list_id) => self.charge_lists.get(charge_list_id).unwrap(),
            None => &[],
        }
    }
    pub(crate) fn get_ship_stance_aids(&self, ship_aid: &AItemId) -> &[AItemId] {
        match self.ship_stances.get(ship_aid) {
            Some(stance_aids) => stance_aids,
            None => &[],
        }
    }
    /// Skills which require the item type as a skill, and levels they need.
    pub(crate) fn get_skills_requiring_skill(&self, required_type_aid: &AItemId) -> &[(AItemId, SkillLevel)] {
        match self.skill_srq_rev_map.get(required_type_aid) {
            Some(requiring_data) => requiring_data,
            None => &[],
        }
    }
    pub(crate) fn get_ship_subsystem_aids(&self, ship_aid: &AItemId) -> &[AItemId] {
        match self.ship_subsystems.get(ship_aid) {
            Some(subsystem_aids) => subsystem_aids,
            None => &[],
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RData {
    pub(crate) fn try_from_a_data(a_data: AData) -> Result<Self, AttrCountError> {
        // Internal parts impose more restrictions on attr ID space, check them here
        if a_data.attrs.data.len() > RAttrId::MAX_INDEX + 1 {
            return Err(AttrCountError {
                count: a_data.attrs.data.len(),
            });
        }
        let mut items = make_items(&a_data.items);
        let mut mutas = make_mutas(&a_data.mutas);
        let mut abils = make_abils(&a_data.abils);
        let (item_lists, item_list_aid_rid_map) = make_item_lists(&a_data.item_lists);
        let (mut attrs, attr_aid_rid_map) = make_attrs(&a_data.attrs);
        let (mut effects, effect_aid_rid_map) = make_effects(&a_data.effects);
        let (mut buffs, buff_aid_rid_map) = make_buffs(&a_data.buffs);
        // Create runtime "constants"
        let attr_consts = RAttrConsts::from_id_map(&attr_aid_rid_map);
        let effect_consts = REffectConsts::from_id_map(&effect_aid_rid_map);
        // Fill in data which wasn't filled during instantiation (e.g. depends on dense storage
        // keys)
        fill_effects(
            &mut effects,
            &a_data.effects,
            &item_list_aid_rid_map,
            &attr_aid_rid_map,
            &effect_aid_rid_map,
            &buff_aid_rid_map,
        );
        // Item data depends on having effect data already filled, so do it after effects
        fill_items(
            &mut items,
            &a_data.items,
            &item_list_aid_rid_map,
            &attr_aid_rid_map,
            &effect_aid_rid_map,
            &attr_consts,
            &effect_consts,
            &effects,
        );
        // Item types get effect list IDs before mutated item processing potentially shares them
        let effect_list_count = fill_item_effect_list_ids(&mut items);
        // Effects are resolved using item and effect data
        let item_effects_pregen = RItemsEffectsPregen::new(&mut items, &effects, &effect_consts);
        // Dynamic item types get charge lists too, so it is done before they are stripped from the
        // item container
        let charge_lists = fill_item_charge_list_ids(&mut items);
        fill_attrs(&mut attrs, &a_data.attrs, &attr_aid_rid_map, &attr_consts);
        fill_buffs(&mut buffs, &a_data.buffs, &attr_aid_rid_map);
        fill_mutas(&mut mutas, &a_data.mutas, &attr_aid_rid_map);
        fill_abils(&mut abils, &effect_aid_rid_map);
        // Extra data
        let rsh_duration_attr_rid = effect_consts
            .adaptive_shield_hardener
            .and_then(|effect_rid| effects.get(effect_rid).unwrap().duration_attr_rid);
        let rah_duration_attr_rid = effect_consts
            .adaptive_armor_hardener
            .and_then(|effect_rid| effects.get(effect_rid).unwrap().duration_attr_rid);
        let muta_pregen = RMutasPregen::new(&items, &a_data.mutas.data, &attr_aid_rid_map, &attr_consts);
        strip_dynamic_types(&a_data.items, &mut items);
        // Adapted data is not needed anymore; freeing it here lets data built from here on, and its
        // temporaries, reuse that memory instead of growing the heap
        drop(a_data);
        fill_effect_remote_resists(&mut effects, &items, &muta_pregen);
        // Modifier templates depend on where effects take resist attribute from, so process them
        // after resists
        let rmod_templates =
            RawModTemplates::make(&mut items, &attrs, &mut effects, &buffs, &attr_consts, &effect_consts);
        let skill_srq_rev_map = make_skill_srq_rev_map(&items);
        for attr_rid in rmod_templates.iter_local_affector_attr_rids() {
            attrs.get_mut(attr_rid).unwrap().local_rmt_affector = true;
        }
        let local_rmt_affectors =
            RLocalRmtAffectors::new(&items, &muta_pregen, effect_list_count, &effects, &rmod_templates);
        let ship_stances = make_ship_items(&items, DetectedItemKind::Stance);
        let ship_subsystems = make_ship_items(&items, DetectedItemKind::Subsystem);
        Ok(Self {
            items,
            item_effects_pregen,
            item_lists,
            attrs,
            attr_aid_rid_map,
            attr_consts,
            effects,
            effect_aid_rid_map,
            effect_consts,
            buffs,
            buff_aid_rid_map,
            mutas,
            muta_pregen,
            abils,
            rmod_templates,
            rmod_template_affectors: local_rmt_affectors,
            rsh_duration_attr_rid,
            rah_duration_attr_rid,
            charge_lists,
            ship_stances,
            ship_subsystems,
            skill_srq_rev_map,
        })
    }
}

// Instantiation
fn make_items(a_items: &AItems) -> RMap<AItemId, RcItem> {
    a_items
        .data
        .values()
        .map(|a_item| (a_item.id, Arc::new(RItem::from_a_item(a_item))))
        .collect()
}

fn make_mutas(a_mutas: &AMutas) -> RMap<AItemId, RcMuta> {
    a_mutas
        .data
        .values()
        .map(|a_muta| (a_muta.id, Arc::new(RMuta::from_a_muta(a_muta))))
        .collect()
}

fn make_abils(a_abils: &AAbils) -> RMap<AAbilId, RAbil> {
    a_abils
        .data
        .values()
        .map(|a_abil| (a_abil.id, RAbil::from_a_abil(a_abil)))
        .collect()
}

fn make_item_lists(a_item_lists: &AItemLists) -> (PDense<RItemListId, RItemList>, RMap<AItemListId, RItemListId>) {
    let mut item_list_aid_rid_map = RMap::with_capacity(a_item_lists.data.len());
    let mut item_lists = PDense::with_capacity(a_item_lists.data.len());
    for a_item_list in a_item_lists.iter() {
        let item_list_rid = item_lists.push(RItemList::from_a_item_list(a_item_list));
        item_list_aid_rid_map.insert(a_item_list.id, item_list_rid);
    }
    (item_lists, item_list_aid_rid_map)
}

fn make_attrs(a_attrs: &AAttrs) -> (PDense<RAttrId, RAttr>, RMap<AAttrId, RAttrId>) {
    let mut attr_aid_rid_map = RMap::with_capacity(a_attrs.data.len());
    let mut attrs = PDense::with_capacity(a_attrs.data.len());
    // Densely stored attrs go first
    let dense_a_attrs = AAttrId::DENSE_ATTRS
        .iter()
        .filter_map(|attr_aid| a_attrs.data.get(attr_aid));
    let sparse_a_attrs = a_attrs
        .iter()
        .filter(|a_attr| !AAttrId::DENSE_ATTRS.contains(&a_attr.id));
    for a_attr in dense_a_attrs.chain(sparse_a_attrs) {
        let attr_rid = attrs.next_id();
        attrs.push(RAttr::from_a_attr(attr_rid, a_attr));
        attr_aid_rid_map.insert(a_attr.id, attr_rid);
    }
    (attrs, attr_aid_rid_map)
}

fn make_effects(a_effects: &AEffects) -> (PDense<REffectId, REffect>, RMap<AEffectId, REffectId>) {
    let mut effect_aid_rid_map = RMap::with_capacity(a_effects.data.len());
    let mut effects = PDense::with_capacity(a_effects.data.len());
    for a_effect in a_effects.iter() {
        let effect_rid = effects.next_id();
        effects.push(REffect::from_a_effect(effect_rid, a_effect));
        effect_aid_rid_map.insert(a_effect.id, effect_rid);
    }
    (effects, effect_aid_rid_map)
}

fn make_buffs(a_buffs: &ABuffs) -> (PDense<RBuffId, RBuff>, RMap<ABuffId, RBuffId>) {
    let mut buff_aid_rid_map = RMap::with_capacity(a_buffs.data.len());
    let mut buffs = PDense::with_capacity(a_buffs.data.len());
    for a_buff in a_buffs.iter() {
        let buff_rid = buffs.push(RBuff::from_a_buff(a_buff));
        buff_aid_rid_map.insert(a_buff.id, buff_rid);
    }
    (buffs, buff_aid_rid_map)
}

// Runtime data filling
fn strip_dynamic_types(a_items: &AItems, r_items: &mut RMap<AItemId, RcItem>) {
    // Dynamic item types exist only as mutated items, which the mutation pregen keeps; item types
    // on their own don't include them, so they never load without a mutation
    for a_item in a_items.data.values().filter(|a_item| a_item.is_dynamic) {
        r_items.remove(&a_item.id);
    }
    r_items.shrink_to_fit();
}

fn fill_effects(
    effects: &mut PDense<REffectId, REffect>,
    a_effects: &AEffects,
    item_list_aid_rid_map: &RMap<AItemListId, RItemListId>,
    attr_aid_rid_map: &RMap<AAttrId, RAttrId>,
    effect_aid_rid_map: &RMap<AEffectId, REffectId>,
    buff_aid_rid_map: &RMap<ABuffId, RBuffId>,
) {
    for r_effect in effects.values_mut() {
        r_effect.fill_runtime(
            &a_effects.data,
            item_list_aid_rid_map,
            attr_aid_rid_map,
            effect_aid_rid_map,
            buff_aid_rid_map,
        );
    }
}

fn fill_items(
    items: &mut RMap<AItemId, RcItem>,
    a_items: &AItems,
    item_list_aid_rid_map: &RMap<AItemListId, RItemListId>,
    attr_aid_rid_map: &RMap<AAttrId, RAttrId>,
    effect_aid_rid_map: &RMap<AEffectId, REffectId>,
    attr_consts: &RAttrConsts,
    effect_consts: &REffectConsts,
    effects: &PDense<REffectId, REffect>,
) {
    for r_item in items.values_mut() {
        Arc::get_mut(r_item).unwrap().fill_runtime(
            &a_items.data,
            item_list_aid_rid_map,
            attr_aid_rid_map,
            effect_aid_rid_map,
            attr_consts,
            effect_consts,
            effects,
        );
    }
}
fn fill_item_effect_list_ids(items: &mut RMap<AItemId, RcItem>) -> usize {
    // Returns the number of effect lists
    let mut effect_list_ids = RMap::new();
    let item_effect_list_ids: Vec<_> = items
        .iter()
        .map(|(&item_aid, r_item)| {
            let next_id = RItemEffectListId::new(effect_list_ids.len());
            let effect_list_id = *effect_list_ids
                .entry(r_item.base.effect_rids.as_ref())
                .or_insert(next_id);
            (item_aid, effect_list_id)
        })
        .collect();
    let effect_list_count = effect_list_ids.len();
    for (item_aid, effect_list_id) in item_effect_list_ids {
        Arc::get_mut(items.get_mut(&item_aid).unwrap())
            .unwrap()
            .base
            .effect_list_id = effect_list_id;
    }
    effect_list_count
}

fn fill_attrs(
    attrs: &mut PDense<RAttrId, RAttr>,
    a_attrs: &AAttrs,
    attr_aid_rid_map: &RMap<AAttrId, RAttrId>,
    attr_consts: &RAttrConsts,
) {
    for r_attr in attrs.values_mut() {
        r_attr.fill_runtime(&a_attrs.data, attr_aid_rid_map);
    }
    // Attribute dependencies can be filled only after all attributes are filled
    let mut attr_deps = Vec::new();
    for (attr_rid, r_attr) in attrs.iter() {
        for limiter_attr_rid in [r_attr.min_attr_rid, r_attr.max_attr_rid].into_iter().flatten() {
            attr_deps.push((limiter_attr_rid, attr_rid));
        }
    }
    if let Some(sec_attr_rid) = attr_consts.security_modifier {
        let zone_attr_rids = [
            attr_consts.hisec_modifier,
            attr_consts.lowsec_modifier,
            attr_consts.nullsec_modifier,
        ];
        for zone_attr_rid in zone_attr_rids.into_iter().flatten() {
            attr_deps.push((zone_attr_rid, sec_attr_rid));
        }
    }
    let mut affector_dependents: RMap<RAttrId, Vec<RAttrId>> = RMap::new();
    for (affector_attr_rid, affectee_attr_rid) in attr_deps {
        let dependent_attr_rids = affector_dependents.entry(affector_attr_rid).or_default();
        if !dependent_attr_rids.contains(&affectee_attr_rid) {
            dependent_attr_rids.push(affectee_attr_rid);
        }
    }
    for (affector_attr_rid, dependent_attr_rids) in affector_dependents {
        attrs.get_mut(affector_attr_rid).unwrap().dependent_attr_rids = dependent_attr_rids.into_boxed_slice();
    }
}

fn fill_buffs(buffs: &mut PDense<RBuffId, RBuff>, a_buffs: &ABuffs, attr_aid_rid_map: &RMap<AAttrId, RAttrId>) {
    for r_buff in buffs.values_mut() {
        r_buff.fill_runtime(&a_buffs.data, attr_aid_rid_map);
    }
}

fn fill_mutas(mutas: &mut RMap<AItemId, RcMuta>, a_mutas: &AMutas, attr_aid_rid_map: &RMap<AAttrId, RAttrId>) {
    for r_muta in mutas.values_mut() {
        Arc::get_mut(r_muta)
            .unwrap()
            .fill_runtime(&a_mutas.data, attr_aid_rid_map);
    }
}

fn fill_abils(abils: &mut RMap<AAbilId, RAbil>, effect_aid_rid_map: &RMap<AEffectId, REffectId>) {
    for r_abil in abils.values_mut() {
        r_abil.fill_runtime(effect_aid_rid_map);
    }
}

// Extra data
fn fill_item_charge_list_ids(items: &mut RMap<AItemId, RcItem>) -> PDense<RChargeListId, Box<[AItemId]>> {
    // Charge lists rely on detected item kinds, so collect data on items using kinds first
    let mut group_charge_aids: RMap<AItemGrpId, Vec<AItemId>> = RMap::new();
    for charge in items
        .values()
        .filter(|item| item.base.detected_kind == Some(DetectedItemKind::Charge))
    {
        group_charge_aids
            .entry(charge.base.grp_id)
            .or_default()
            .push(charge.base.aid);
    }
    let modules = items.values().filter(|item| {
        matches!(
            item.base.detected_kind,
            Some(DetectedItemKind::ModuleHigh | DetectedItemKind::ModuleMid | DetectedItemKind::ModuleLow)
        )
    });
    // Compose reverse map first, to store each list once
    let mut charge_lists_reverse = RMap::new();
    let mut module_charge_list_ids = Vec::new();
    for module in modules {
        // Only charges of groups the module allows can pass, the rest is not looked at
        let mut charge_aids = module
            .base
            .charge_limit
            .group_ids
            .iter()
            .filter_map(|grp_aid| group_charge_aids.get(grp_aid))
            .flatten()
            .copied()
            .filter(|charge_aid| {
                let charge_rib = &items.get(charge_aid).unwrap().base;
                !is_charge_group_mismatch(&module.base, charge_rib)
                    && !is_charge_size_mismatch(&module.base, charge_rib)
                    && !is_charge_volume_mismatch(&module.base, charge_rib)
            })
            .collect_vec();
        if charge_aids.is_empty() {
            continue;
        }
        charge_aids.sort_unstable();
        let next_id = RChargeListId::new(charge_lists_reverse.len());
        let charge_list_id = *charge_lists_reverse
            .entry(charge_aids.into_boxed_slice())
            .or_insert(next_id);
        module_charge_list_ids.push((module.base.aid, charge_list_id));
    }
    for (module_aid, charge_list_id) in module_charge_list_ids {
        Arc::get_mut(items.get_mut(&module_aid).unwrap())
            .unwrap()
            .base
            .charge_list_id = Some(charge_list_id);
    }
    // Compose direct map
    let mut charge_lists = PDense::with_capacity(charge_lists_reverse.len());
    for (charge_aids, _) in charge_lists_reverse
        .into_iter()
        .sorted_unstable_by_key(|(_, charge_list_id)| charge_list_id.index())
    {
        charge_lists.push(charge_aids);
    }
    charge_lists
}

fn make_skill_srq_rev_map(items: &RMap<AItemId, RcItem>) -> RMap<AItemId, Box<[(AItemId, SkillLevel)]>> {
    let mut rev_map: RMap<AItemId, Vec<(AItemId, SkillLevel)>> = RMap::new();
    for skill in items
        .values()
        .filter(|item| item.base.detected_kind == Some(DetectedItemKind::Skill))
    {
        for (&required_aid, &level) in skill.base.srqs.iter() {
            rev_map.entry(required_aid).or_default().push((skill.base.aid, level));
        }
    }
    rev_map
        .into_iter()
        .map(|(required_aid, mut requiring_data)| {
            requiring_data.sort_unstable_by_key(|(requiring_aid, _)| *requiring_aid);
            (required_aid, requiring_data.into())
        })
        .collect()
}

fn make_ship_items(items: &RMap<AItemId, RcItem>, item_kind: DetectedItemKind) -> RMap<AItemId, Box<[AItemId]>> {
    // Ship items rely on detected item kinds, so collect data on items using kinds first
    let kind_items = items
        .values()
        .filter(|item| item.base.detected_kind == Some(item_kind))
        .collect_vec();
    let ships = items
        .values()
        .filter(|item| matches!(item.base.detected_kind, Some(DetectedItemKind::Ship)));
    // Collect data itself into map
    let mut ship_items = RMap::new();
    for ship in ships {
        // Item can be used by ships its ship limit accepts, or by any ship when it has no limit
        let mut item_aids = kind_items
            .iter()
            .filter(|item| match &item.base.ship_limit {
                Some(ship_limit) => {
                    ship_limit.type_aids.contains(&ship.base.aid) || ship_limit.group_aids.contains(&ship.base.grp_id)
                }
                None => true,
            })
            .map(|item| item.base.aid)
            .collect_vec();
        if item_aids.is_empty() {
            continue;
        }
        item_aids.sort_unstable();
        ship_items.insert(ship.base.aid, item_aids.into_boxed_slice());
    }
    ship_items
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::rd::RSkill;

    impl RData {
        pub(crate) fn iter_skills(&self) -> impl Iterator<Item = (AItemId, &RSkill)> {
            self.items
                .values()
                .filter_map(|item| Some((item.base.aid, item.base.skill.as_deref()?)))
        }
    }
}
