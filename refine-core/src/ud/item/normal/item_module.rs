use crate::{
    Count, EffectMode, ItemId, ItemKind, ModuleRack, ModuleState, OptionalReload, OrderedPos, PValue, Spool,
    ad::{AEffectId, AItemId},
    err::basic::ItemNotMutatedError,
    rd::{RAttrId, RData, REffectId, RItemBase, RItemEffectOptions, RItemFlexData, RState},
    ud::{
        UAttrMutationRequest, UData, UFitId, UItemId, UItemMutationRequest,
        err::{ItemMutatedError, MutatorInplaceError},
        item::normal::{ItemMutationData, REffs, UEffectModeOverrideIter, UEffectUpdates, UItemBaseMutable, UProjs},
    },
};

#[derive(Clone)]
pub(crate) struct UModule {
    base: UItemBaseMutable,
    fit_uid: UFitId,
    rack: ModuleRack,
    pos: OrderedPos,
    charge_uid: Option<UItemId>,
    projs: UProjs,
    // Optional settings related to cycling
    spool_override: Option<Spool>,
    optional_reload_override: Option<OptionalReload>,
}
impl UModule {
    pub(crate) fn new(
        item_id: ItemId,
        type_aid: AItemId,
        fit_uid: UFitId,
        module_state: ModuleState,
        rack: ModuleRack,
        pos: OrderedPos,
        mutation: Option<UItemMutationRequest>,
        charge_uid: Option<UItemId>,
        r_data: &RData,
    ) -> Self {
        Self {
            base: UItemBaseMutable::new(item_id, type_aid, module_state.into_r_state(), mutation, r_data),
            fit_uid,
            rack,
            pos,
            charge_uid,
            projs: UProjs::new(),
            spool_override: None,
            optional_reload_override: None,
        }
    }
    pub(in crate::ud::item::normal) fn get_item_kind() -> ItemKind {
        ItemKind::Module
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item base methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UModule {
    // User data
    pub(crate) fn get_item_id(&self) -> ItemId {
        self.base.get_item_id()
    }
    pub(crate) fn get_base_type_aid(&self) -> AItemId {
        self.base.get_base_type_aid()
    }
    pub(crate) fn set_base_type_aid(&mut self, type_aid: AItemId, r_data: &RData) {
        self.base.set_base_type_aid(type_aid, r_data);
    }
    pub(crate) fn try_set_base_type_aid_inplace(
        &mut self,
        type_aid: AItemId,
        r_data: &RData,
        changed_attr_rids: &mut Vec<RAttrId>,
    ) -> bool {
        self.base
            .try_set_base_type_aid_inplace(type_aid, r_data, changed_attr_rids)
    }
    pub(crate) fn get_rendered_type_aid(&self) -> AItemId {
        self.base.get_rendered_type_aid()
    }
    pub(crate) fn get_state(&self) -> RState {
        self.base.get_state()
    }
    pub(crate) fn get_reffs(&self) -> Option<&REffs> {
        self.base.get_reffs()
    }
    pub(crate) fn update_reffs(&mut self, reuse_eupdates: &mut UEffectUpdates, r_data: &RData) {
        self.base.update_reffs(reuse_eupdates, r_data, RItemEffectOptions::NONE);
    }
    pub(crate) fn stop_all_reffs(&mut self, reuse_eupdates: &mut UEffectUpdates, r_data: &RData) {
        self.base
            .stop_all_reffs(reuse_eupdates, r_data, RItemEffectOptions::NONE)
    }
    pub(in crate::ud::item::normal) fn remove_stopped_reffs(&mut self, eupdates: &UEffectUpdates) {
        self.base.remove_stopped_reffs(eupdates);
    }
    pub(in crate::ud::item::normal) fn get_effect_mode_by_rid(&self, effect_rid: REffectId) -> EffectMode {
        self.base.get_effect_mode_by_rid(effect_rid)
    }
    pub(in crate::ud::item::normal) fn iter_effect_mode_overrides(&self) -> UEffectModeOverrideIter<'_> {
        self.base.iter_effect_mode_overrides()
    }
    pub(in crate::ud::item::normal) fn set_effect_mode(
        &mut self,
        effect_aid: AEffectId,
        effect_mode: EffectMode,
        r_data: &RData,
    ) -> EffectMode {
        self.base.set_effect_mode(effect_aid, effect_mode, r_data)
    }
    pub(in crate::ud::item::normal) fn set_effect_modes(
        &mut self,
        effect_modes: impl Iterator<Item = (AEffectId, EffectMode)>,
        r_data: &RData,
    ) -> bool {
        self.base.set_effect_modes(effect_modes, r_data)
    }
    // Runtime data
    pub(crate) fn get_r_item_base(&self) -> Option<&RItemBase> {
        self.base.get_r_item_base()
    }
    pub(crate) fn get_r_item_flex_data(&self) -> Option<&RItemFlexData> {
        self.base.get_r_item_flex_data()
    }
    pub(crate) fn is_loaded(&self) -> bool {
        self.base.is_loaded()
    }
    pub(in crate::ud::item::normal) fn r_data_changed(&mut self, r_data: &RData) {
        self.base.r_data_changed(r_data);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Mutation-specific methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UModule {
    pub(crate) fn get_mutation_data(&self) -> Option<&ItemMutationData> {
        self.base.get_mutation_data()
    }
    pub(crate) fn get_mutator_type_aid(&self) -> Option<AItemId> {
        self.base.get_mutator_type_aid()
    }
    pub(crate) fn mutate(&mut self, mutation: UItemMutationRequest, r_data: &RData) -> Result<(), ItemNotMutatedError> {
        self.base.mutate(mutation, r_data)
    }
    pub(crate) fn change_mutation_attr(
        &mut self,
        r_data: &RData,
        attr_mutation: &mut UAttrMutationRequest,
    ) -> Result<Option<RAttrId>, ItemMutatedError> {
        self.base.change_mutation_attr(r_data, attr_mutation)
    }
    pub(crate) fn change_mutation_attrs(
        &mut self,
        r_data: &RData,
        attr_mutations: &mut [UAttrMutationRequest],
        changed_attr_rids: &mut Vec<RAttrId>,
    ) -> Result<(), ItemMutatedError> {
        self.base
            .change_mutation_attrs(r_data, attr_mutations, changed_attr_rids)
    }
    pub(crate) fn change_mutation_attrs_unrecorded(
        &mut self,
        r_data: &RData,
        attr_mutations: &[UAttrMutationRequest],
        changed_attr_rids: &mut Vec<RAttrId>,
    ) -> Result<(), ItemMutatedError> {
        self.base
            .change_mutation_attrs_unrecorded(r_data, attr_mutations, changed_attr_rids)
    }
    pub(crate) fn set_mutator_type_aid_replace(
        &mut self,
        mutator_type_aid: AItemId,
        r_data: &RData,
    ) -> Result<(), ItemMutatedError> {
        self.base.set_mutator_type_aid_replace(mutator_type_aid, r_data)
    }
    pub(crate) fn try_set_mutator_type_aid_inplace(
        &mut self,
        mutator_type_aid: AItemId,
        r_data: &RData,
        changed_attr_rids: &mut Vec<RAttrId>,
    ) -> Result<(), MutatorInplaceError> {
        self.base
            .try_set_mutator_type_aid_inplace(mutator_type_aid, r_data, changed_attr_rids)
    }
    pub(crate) fn unmutate(&mut self, r_data: &RData) -> Result<ItemMutationData, ItemMutatedError> {
        self.base.unmutate(r_data)
    }
    pub(crate) fn restore_mutation(&mut self, item_mutation_data: ItemMutationData, r_data: &RData) {
        self.base.restore_mutation(item_mutation_data, r_data)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item-specific methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UModule {
    pub(crate) fn get_module_state(&self) -> ModuleState {
        ModuleState::from_r_state(self.base.get_state())
    }
    pub(crate) fn set_module_state(&mut self, state: ModuleState) {
        self.base.set_state(state.into_r_state())
    }
    pub(crate) fn get_fit_uid(&self) -> UFitId {
        self.fit_uid
    }
    pub(crate) fn get_rack(&self) -> ModuleRack {
        self.rack
    }
    pub(crate) fn get_pos(&self) -> OrderedPos {
        self.pos
    }
    pub(in crate::ud::item::normal) fn get_pos_mut(&mut self) -> &mut OrderedPos {
        &mut self.pos
    }
    pub(crate) fn get_charge_uid(&self) -> Option<UItemId> {
        self.charge_uid
    }
    pub(crate) fn set_charge_uid(&mut self, charge_uid: Option<UItemId>) {
        self.charge_uid = charge_uid
    }
    pub(crate) fn get_charge_count(&self, u_data: &UData) -> Option<Count> {
        // No charge - no info
        let charge_uid = self.get_charge_uid()?;
        let charge_item = u_data.items.get(charge_uid);
        let module_capacity = match self.get_r_item_base() {
            Some(rib) => rib.capacity,
            // Module not loaded - no info
            _ => {
                return None;
            }
        };
        let charge_volume = match charge_item.get_r_item_base() {
            Some(rib) if rib.volume != PValue::ZERO => rib.volume,
            // Charge not loaded or has 0 volume - no info
            _ => {
                return None;
            }
        };
        let charge_count = Count::from_pvalue_trunced(module_capacity / charge_volume);
        Some(charge_count)
    }
    pub(crate) fn get_projs(&self) -> &UProjs {
        &self.projs
    }
    pub(crate) fn get_projs_mut(&mut self) -> &mut UProjs {
        &mut self.projs
    }
    pub(crate) fn get_spool_override(&self) -> Option<Spool> {
        self.spool_override
    }
    pub(crate) fn set_spool_override(&mut self, spool_override: Option<Spool>) {
        self.spool_override = spool_override
    }
    pub(crate) fn get_optional_reload_override(&self) -> Option<OptionalReload> {
        self.optional_reload_override
    }
    pub(crate) fn set_optional_reload_override(&mut self, optional_reload_override: Option<OptionalReload>) {
        self.optional_reload_override = optional_reload_override
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use itertools::Itertools;

    use super::*;
    use crate::dbg::DebugResult;

    impl UModule {
        pub(in crate::ud::item::normal) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                base,
                fit_uid,
                charge_uid,
                projs,
                // Not checked
                rack: _,
                pos: _,
                spool_override: _,
                optional_reload_override: _,
            } = self;
            base.consistency_check(u_data, RItemEffectOptions::NONE)?;
            fit_uid.consistency_check(u_data)?;
            if let Some(charge_uid) = charge_uid {
                charge_uid.consistency_check(u_data, false)?;
            }
            projs.consistency_check(u_data)?;
            // Radius of projector should match radius of ship, radius of projectee should match
            // projectee items
            let ship_radius = u_data.get_fit_ship_radius(*fit_uid);
            for (projectee_uid, proj_data) in projs.iter() {
                let Some(proj_data) = proj_data else {
                    return Err(Default::default());
                };
                if proj_data.get_src_radius() != ship_radius {
                    return Err(Default::default());
                }
                if proj_data.get_tgt_radius() != u_data.items.get(projectee_uid).get_direct_radius() {
                    return Err(Default::default());
                }
            }
            // If module has a charge, make sure projections on them match
            if let Some(charge_uid) = *charge_uid {
                let module_projs = projs.iter().sorted().collect_vec();
                let charge_projs = u_data
                    .items
                    .get(charge_uid)
                    .dc_charge()
                    .unwrap()
                    .get_projs()
                    .iter()
                    .sorted()
                    .collect_vec();
                if module_projs != charge_projs {
                    return Err(Default::default());
                }
            }
            Ok(())
        }
    }
}
