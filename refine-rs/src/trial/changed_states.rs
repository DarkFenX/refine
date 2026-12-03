use rc::{ItemCommon, Lender};

use crate::{ItemId, MinionState, util::RMap};

pub(super) struct ChangedStates {
    drones: RMap<ItemId, MinionState>,
    fighters: RMap<ItemId, MinionState>,
}
impl ChangedStates {
    pub(super) fn switch(
        core_fit: &mut rc::Fit,
        drone_state: Option<MinionState>,
        fighter_state: Option<MinionState>,
    ) -> Self {
        let mut old_states = Self {
            drones: RMap::default(),
            fighters: RMap::default(),
        };
        if let Some(state) = drone_state {
            core_fit.iter_drones().for_each(|mut core_drone| {
                let old_state = core_drone.get_state();
                if old_state != state {
                    old_states.drones.insert(core_drone.get_item_id(), old_state);
                    core_drone.set_state(state);
                }
            });
        }
        if let Some(state) = fighter_state {
            core_fit.iter_fighters().for_each(|mut core_fighter| {
                let old_state = core_fighter.get_state();
                if old_state != state {
                    old_states.fighters.insert(core_fighter.get_item_id(), old_state);
                    core_fighter.set_state(state);
                }
            });
        }
        old_states
    }
    pub(super) fn restore(self, core_fit: &mut rc::Fit) {
        if !self.drones.is_empty() {
            core_fit.iter_drones().for_each(|mut core_drone| {
                if let Some(&old_state) = self.drones.get(&core_drone.get_item_id()) {
                    core_drone.set_state(old_state);
                }
            });
        }
        if !self.fighters.is_empty() {
            core_fit.iter_fighters().for_each(|mut core_fighter| {
                if let Some(&old_state) = self.fighters.get(&core_fighter.get_item_id()) {
                    core_fighter.set_state(old_state);
                }
            });
        }
    }
}
