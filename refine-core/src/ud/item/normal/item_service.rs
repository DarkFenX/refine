use crate::{
    EffectMode, ItemId, ItemKind, OrderedPos, ServiceState,
    ad::{AEffectId, AItemId},
    rd::{RData, REffectId, RItemBase, RItemEffectOptions, RItemFlexData, RState},
    ud::{
        UFitId,
        item::normal::{REffs, UEffectModeOverrideIter, UEffectUpdates, UItemBase},
    },
};

#[derive(Clone)]
pub(crate) struct UService {
    base: UItemBase,
    fit_uid: UFitId,
    pos: OrderedPos,
}
impl UService {
    pub(crate) fn new(
        item_id: ItemId,
        type_aid: AItemId,
        fit_uid: UFitId,
        service_state: ServiceState,
        pos: OrderedPos,
        r_data: &RData,
    ) -> Self {
        Self {
            base: UItemBase::new(item_id, type_aid, service_state.into_r_state(), r_data),
            fit_uid,
            pos,
        }
    }
    pub(in crate::ud::item::normal) fn get_item_kind() -> ItemKind {
        ItemKind::Service
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item base methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UService {
    // User data
    pub(crate) fn get_item_id(&self) -> ItemId {
        self.base.get_item_id()
    }
    pub(crate) fn get_type_aid(&self) -> AItemId {
        self.base.get_type_aid()
    }
    pub(crate) fn set_type_aid(&mut self, type_aid: AItemId, r_data: &RData) {
        self.base.set_type_aid(type_aid, r_data);
    }
    pub(crate) fn get_state(&self) -> RState {
        self.base.get_state()
    }
    pub(in crate::ud::item::normal) fn get_reffs(&self) -> Option<&REffs> {
        self.base.get_reffs()
    }
    pub(crate) fn update_reffs(&mut self, reuse_eupdates: &mut UEffectUpdates, r_data: &RData) {
        self.base.update_reffs(reuse_eupdates, r_data, RItemEffectOptions::NONE);
    }
    pub(in crate::ud::item::normal) fn stop_all_reffs(&mut self, reuse_eupdates: &mut UEffectUpdates, r_data: &RData) {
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
// Item-specific methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UService {
    pub(crate) fn get_service_state(&self) -> ServiceState {
        ServiceState::from_r_state(self.base.get_state())
    }
    pub(crate) fn set_service_state(&mut self, state: ServiceState) {
        self.base.set_state(state.into_r_state())
    }
    pub(crate) fn get_fit_uid(&self) -> UFitId {
        self.fit_uid
    }
    pub(crate) fn get_pos(&self) -> OrderedPos {
        self.pos
    }
    pub(in crate::ud::item::normal) fn get_pos_mut(&mut self) -> &mut OrderedPos {
        &mut self.pos
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl UService {
        pub(in crate::ud::item::normal) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { base, fit_uid, pos: _ } = self;
            base.consistency_check(u_data, RItemEffectOptions::NONE)?;
            fit_uid.consistency_check(u_data)?;
            Ok(())
        }
    }
}
