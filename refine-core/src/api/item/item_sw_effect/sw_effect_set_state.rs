use crate::{
    SwEffect,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> SwEffect<'sol> {
    pub fn set_state(&mut self, state: bool) {
        self.sol.internal_set_sw_effect_state_inner::<true>(self.uid, state);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_sw_effect_state(&mut self, sw_effect_uid: UItemId, state: bool) {
        self.internal_set_sw_effect_state_inner::<false>(sw_effect_uid, state);
    }
    fn internal_set_sw_effect_state_inner<const SCREEN: bool>(&mut self, sw_effect_uid: UItemId, state: bool) {
        let u_sw_effect = self.u_data.items.get_mut(sw_effect_uid).dc_sw_effect_mut().unwrap();
        if SCREEN && state == u_sw_effect.get_sw_effect_state() {
            return;
        }
        if self.undo.is_recording() {
            self.undo.record(UndoStep::SwEffectState(
                sw_effect_uid,
                u_sw_effect.get_sw_effect_state(),
            ));
        }
        let old_a_state = u_sw_effect.get_state();
        u_sw_effect.set_sw_effect_state(state);
        let new_a_state = u_sw_effect.get_state();
        u_sw_effect.update_reffs(&mut self.reuse.eupdates, self.u_data.src.get_rd());
        SolCore::util_switch_item_state(
            &mut self.u_data,
            &mut self.svc,
            sw_effect_uid,
            old_a_state,
            new_a_state,
            &self.reuse.eupdates,
        );
    }
}
