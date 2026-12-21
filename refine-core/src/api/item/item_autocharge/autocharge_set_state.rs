use crate::{
    Autocharge,
    sol::{SolCore, UndoStep},
    ud::UItemId,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Autocharge<'sol> {
    pub fn set_state(&mut self, state: bool) {
        self.sol.internal_set_autocharge_state_inner::<true>(self.uid, state);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_set_autocharge_state(&mut self, autocharge_uid: UItemId, state: bool) {
        self.internal_set_autocharge_state_inner::<false>(autocharge_uid, state);
    }
    fn internal_set_autocharge_state_inner<const SCREEN: bool>(&mut self, autocharge_uid: UItemId, state: bool) {
        let u_autocharge = self.u_data.items.get_mut(autocharge_uid).dc_autocharge_mut().unwrap();
        if SCREEN && state == !u_autocharge.get_force_disabled() {
            return;
        }
        if self.undo.is_recording() {
            self.undo.record(UndoStep::AutochargeState(
                autocharge_uid,
                !u_autocharge.get_force_disabled(),
            ));
        }
        let old_r_state = u_autocharge.get_state();
        u_autocharge.set_force_disabled(!state);
        let new_r_state = u_autocharge.get_state();
        u_autocharge.update_reffs(&mut self.reuse.eupdates, self.u_data.src.get_rd());
        SolCore::util_switch_item_state(
            &mut self.u_data,
            &mut self.svc,
            autocharge_uid,
            old_r_state,
            new_r_state,
            &self.reuse.eupdates,
        );
    }
}
