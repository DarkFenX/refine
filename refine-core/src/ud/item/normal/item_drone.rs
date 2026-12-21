use crate::{
    EffectMode, ItemId, ItemKind, MinionState, NpcProp, PValue,
    ad::{AEffectId, AItemId},
    err::basic::ItemNotMutatedError,
    rd::{RAttrId, RData, REffectId, RItemBase, RItemEffectOptions, RItemFlexData, RState},
    ud::{
        UAttrMutationRequest, UFitId, UItemMutationRequest,
        err::{ItemMutatedError, MutatorInplaceError},
        item::normal::{
            ItemMutationData, REffs, UEffectModeOverrideIter, UEffectUpdates, UItemBaseMutable, UPhysics, UProjs,
        },
    },
};

#[derive(Clone)]
pub(crate) struct UDrone {
    base: UItemBaseMutable,
    fit_uid: UFitId,
    physics: UPhysics,
    npc_prop_override: Option<NpcProp>,
    projs: UProjs,
}
impl UDrone {
    pub(crate) fn new(
        item_id: ItemId,
        type_aid: AItemId,
        fit_uid: UFitId,
        drone_state: MinionState,
        mutation: Option<UItemMutationRequest>,
        physics: UPhysics,
        r_data: &RData,
    ) -> Self {
        Self {
            base: UItemBaseMutable::new(item_id, type_aid, drone_state.into_r_state(), mutation, r_data),
            fit_uid,
            physics,
            npc_prop_override: None,
            projs: UProjs::new(),
        }
    }
    pub(in crate::ud::item::normal) fn get_item_kind() -> ItemKind {
        ItemKind::Drone
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item base methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UDrone {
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
        self.base
            .update_reffs(reuse_eupdates, r_data, RItemEffectOptions::FORCE_ACTIVE_NONDEFEFF);
    }
    pub(in crate::ud::item::normal) fn stop_all_reffs(&mut self, reuse_eupdates: &mut UEffectUpdates, r_data: &RData) {
        self.base
            .stop_all_reffs(reuse_eupdates, r_data, RItemEffectOptions::FORCE_ACTIVE_NONDEFEFF)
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
impl UDrone {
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
impl UDrone {
    pub(crate) fn get_drone_state(&self) -> MinionState {
        MinionState::from_r_state(self.base.get_state())
    }
    pub(crate) fn set_drone_state(&mut self, state: MinionState) {
        self.base.set_state(state.into_r_state())
    }
    pub(crate) fn get_fit_uid(&self) -> UFitId {
        self.fit_uid
    }
    pub(in crate::ud::item::normal) fn get_radius(&self) -> PValue {
        match self.get_r_item_base() {
            Some(rib) => rib.radius,
            None => PValue::ZERO,
        }
    }
    pub(crate) fn get_physics(&self) -> &UPhysics {
        &self.physics
    }
    pub(crate) fn get_physics_mut(&mut self) -> &mut UPhysics {
        &mut self.physics
    }
    pub(crate) fn get_npc_prop_override(&self) -> Option<NpcProp> {
        self.npc_prop_override
    }
    pub(crate) fn set_npc_prop_override(&mut self, npc_prop_override: Option<NpcProp>) {
        self.npc_prop_override = npc_prop_override
    }
    pub(crate) fn get_projs(&self) -> &UProjs {
        &self.projs
    }
    pub(crate) fn get_projs_mut(&mut self) -> &mut UProjs {
        &mut self.projs
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl UDrone {
        pub(in crate::ud::item::normal) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                base,
                fit_uid,
                projs,
                // Not checked
                physics: _,
                npc_prop_override: _,
            } = self;
            base.consistency_check(u_data, RItemEffectOptions::FORCE_ACTIVE_NONDEFEFF)?;
            fit_uid.consistency_check(u_data)?;
            projs.consistency_check(u_data)?;
            // Radius of projector should match radius of drone, radius of projectee should match
            // projectee items
            let drone_radius = self.get_radius();
            for (projectee_uid, proj_data) in projs.iter() {
                let Some(proj_data) = proj_data else {
                    return Err(Default::default());
                };
                if proj_data.get_src_radius() != drone_radius {
                    return Err(Default::default());
                }
                if proj_data.get_tgt_radius() != u_data.items.get(projectee_uid).get_direct_radius() {
                    return Err(Default::default());
                }
            }
            Ok(())
        }
    }
}
