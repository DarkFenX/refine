use crate::{
    AddMode, ModuleRack, ModuleState, PValue, RemoveMode,
    ad::AItemId,
    sol::SolCore,
    ud::{UFitId, UItem, UItemId, UItemMutationRequest},
};

/// Rig or low slot module which can be fitted.
pub(in crate::api::fit::opt_dmg) struct OptDmgItem {
    // Position in the list passed by the caller, the one mutated candidates are in for those
    pub(in crate::api::fit::opt_dmg) input_index: usize,
    // Base item type for mutated candidates
    pub(in crate::api::fit::opt_dmg) type_aid: AItemId,
    pub(in crate::api::fit::opt_dmg) is_rig: bool,
    pub(in crate::api::fit::opt_dmg) state: ModuleState,
    pub(in crate::api::fit::opt_dmg) price: PValue,
    pub(in crate::api::fit::opt_dmg) mutation: Option<UItemMutationRequest>,
}

impl OptDmgItem {
    /// Whether any count of them can be fitted, mutated ones exist in one instance.
    pub(in crate::api::fit::opt_dmg) fn is_unlimited(&self) -> bool {
        self.mutation.is_none()
    }
}

impl SolCore {
    /// Returns nothing if there is no free position, which can be the case if the fit was changed
    /// after the plan was made.
    pub(in crate::api::fit::opt_dmg) fn add_opt_dmg_item(
        &mut self,
        fit_uid: UFitId,
        item: &OptDmgItem,
    ) -> Option<UItemId> {
        self.reuse.merged_items_cache.clear();
        if item.is_rig {
            return self.internal_add_rig(fit_uid, AddMode::Equip, item.type_aid).ok();
        }
        self.internal_add_module(
            fit_uid,
            ModuleRack::Low,
            AddMode::Equip,
            item.type_aid,
            item.state,
            item.mutation.clone(),
            None,
        )
        .ok()
    }
    pub(in crate::api::fit::opt_dmg) fn remove_opt_dmg_item(&mut self, item_uid: UItemId) {
        self.reuse.merged_items_cache.clear();
        match self.u_data.items.get(item_uid) {
            UItem::Rig(..) => self.internal_remove_rig(item_uid, RemoveMode::Free),
            _ => self.internal_remove_module(item_uid, RemoveMode::Free),
        }
    }
}
