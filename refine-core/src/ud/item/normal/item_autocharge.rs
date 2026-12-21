use crate::{
    EffectMode, ItemId, ItemKind,
    ad::{AEffectId, AItemId},
    rd::{RData, REffectId, RItemBase, RItemEffectOptions, RItemFlexData, RState},
    ud::{
        UFitId, UItemId,
        item::normal::{REffs, UEffectModeOverrideIter, UEffectUpdates, UItemBase, UProjs},
    },
};

#[derive(Clone)]
pub(crate) struct UAutocharge {
    base: UItemBase,
    fit_uid: UFitId,
    cont_item_uid: UItemId,
    cont_effect_rid: REffectId,
    projs: UProjs,
    activated: bool,
    force_disabled: bool,
}
impl UAutocharge {
    pub(crate) fn new(
        item_id: ItemId,
        type_aid: AItemId,
        fit_uid: UFitId,
        cont_item_uid: UItemId,
        cont_effect_rid: REffectId,
        projs: UProjs,
        activated: bool,
        force_disabled: bool,
        r_data: &RData,
    ) -> Self {
        Self {
            base: UItemBase::new(item_id, type_aid, get_state(activated, force_disabled), r_data),
            fit_uid,
            cont_item_uid,
            cont_effect_rid,
            projs,
            activated,
            force_disabled,
        }
    }
    pub(in crate::ud::item::normal) fn get_item_kind() -> ItemKind {
        ItemKind::Autocharge
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item base methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UAutocharge {
    // User data
    pub(crate) fn get_item_id(&self) -> ItemId {
        self.base.get_item_id()
    }
    pub(crate) fn get_type_aid(&self) -> AItemId {
        self.base.get_type_aid()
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
    pub(in crate::ud::item::normal) fn get_r_item_base(&self) -> Option<&RItemBase> {
        self.base.get_r_item_base()
    }
    pub(in crate::ud::item::normal) fn get_r_item_flex_data(&self) -> Option<&RItemFlexData> {
        self.base.get_r_item_flex_data()
    }
    pub(crate) fn is_loaded(&self) -> bool {
        self.base.is_loaded()
    }
    pub(in crate::ud::item::normal) fn r_data_changed(&mut self, _r_data: &RData) {
        // Just panic to expose attempts to reload it, since autocharges should never be reloaded.
        // Instead, they are removed and re-added when parent item changes.
        unreachable!("autocharges should be removed/added outside of autocharge item handler");
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item-specific methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl UAutocharge {
    pub(crate) fn set_activated(&mut self, activated: bool) {
        // No changes to state - nothing to do
        if self.activated == activated {
            return;
        }
        self.activated = activated;
        self.base.set_state(get_state(self.activated, self.force_disabled));
    }
    pub(crate) fn get_force_disabled(&self) -> bool {
        self.force_disabled
    }
    pub(crate) fn set_force_disabled(&mut self, force_disabled: bool) {
        // No changes to state - nothing to do
        if self.force_disabled == force_disabled {
            return;
        }
        self.force_disabled = force_disabled;
        self.base.set_state(get_state(self.activated, self.force_disabled));
    }
    pub(crate) fn get_fit_uid(&self) -> UFitId {
        self.fit_uid
    }
    pub(crate) fn get_cont_item_uid(&self) -> UItemId {
        self.cont_item_uid
    }
    pub(crate) fn get_cont_effect_rid(&self) -> REffectId {
        self.cont_effect_rid
    }
    pub(crate) fn get_projs(&self) -> &UProjs {
        &self.projs
    }
    pub(crate) fn get_projs_mut(&mut self) -> &mut UProjs {
        &mut self.projs
    }
}

fn get_state(activated: bool, force_disabled: bool) -> RState {
    match force_disabled {
        true => RState::Disabled,
        false => match activated {
            true => RState::Active,
            false => RState::Offline,
        },
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl UAutocharge {
        pub(in crate::ud::item::normal) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                base,
                fit_uid,
                cont_item_uid,
                cont_effect_rid,
                projs,
                // Not checked
                activated: _,
                force_disabled: _,
            } = self;
            base.consistency_check(u_data, RItemEffectOptions::NONE)?;
            fit_uid.consistency_check(u_data)?;
            // Autocharges should exist only for containers which are loaded
            cont_item_uid.consistency_check(u_data, true)?;
            // Autocharges should exist only for effects available on current source
            cont_effect_rid.consistency_check(u_data)?;
            // Effect ID should be available on containing item
            if !u_data
                .items
                .get(*cont_item_uid)
                .get_r_item_base()
                .unwrap()
                .effect_rids
                .contains(cont_effect_rid)
            {
                return Err(Default::default());
            }
            projs.consistency_check(u_data)?;
            Ok(())
        }
    }
}
