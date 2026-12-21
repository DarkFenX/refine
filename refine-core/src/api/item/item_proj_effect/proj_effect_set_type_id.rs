use crate::{
    ItemTypeId, ProjEffect,
    ad::AItemId,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> ProjEffect<'sol> {
    /// Set type ID, replacing currently used EVE item by another, preserving all the user data.
    pub fn set_type_id(&mut self, type_id: ItemTypeId) {
        self.sol.internal_set_proj_effect_type_aid(self.uid, type_id.into_aid())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_proj_effect_type_aid(&mut self, proj_effect_uid: UItemId, type_aid: AItemId) {
        let u_item = self.u_data.items.get(proj_effect_uid);
        let old_type_aid = u_item.get_base_type_aid();
        if old_type_aid == type_aid {
            return;
        }
        SolCore::util_remove_proj_effect(
            &mut self.u_data,
            &mut self.svc,
            proj_effect_uid,
            &mut self.reuse.eupdates,
        );
        let u_proj_effect = self.u_data.items.get_mut(proj_effect_uid).dc_proj_effect_mut().unwrap();
        u_proj_effect.set_type_aid(type_aid, self.u_data.src.get_rd());
        if self.undo.is_recording() {
            self.undo
                .record(UndoStep::ProjEffectType(proj_effect_uid, old_type_aid));
        }
        SolCore::util_add_proj_effect(
            &mut self.u_data,
            &mut self.svc,
            proj_effect_uid,
            &mut self.reuse.eupdates,
        );
    }
}
