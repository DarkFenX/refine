use rc::{ItemCommon, Lender};

use crate::{
    ItemId, ModRack, ModuleState,
    util::{AssignCompact, RMap},
};

pub(super) struct ChangedStates {
    modules: RMap<ItemId, ModuleState>,
}
impl ChangedStates {
    pub(super) fn switch(core_fit: &mut rc::Fit, module_states: AssignCompact<ItemId, ModuleState>) -> Self {
        let mut old_states = Self {
            modules: RMap::default(),
        };
        if module_states.is_empty() {
            return old_states;
        }
        let new_states = module_states.into_map();
        for rack in [ModRack::High, ModRack::Mid, ModRack::Low] {
            core_fit.iter_modules(rack).for_each(|mut core_module| {
                let item_id = core_module.get_item_id();
                if let Some(&state) = new_states.get(&item_id) {
                    let old_state = core_module.get_state();
                    if old_state != state {
                        old_states.modules.insert(item_id, old_state);
                        core_module.set_state(state);
                    }
                }
            });
        }
        old_states
    }
    pub(super) fn restore(self, core_fit: &mut rc::Fit) {
        if self.modules.is_empty() {
            return;
        }
        for rack in [ModRack::High, ModRack::Mid, ModRack::Low] {
            core_fit.iter_modules(rack).for_each(|mut core_module| {
                if let Some(&old_state) = self.modules.get(&core_module.get_item_id()) {
                    core_module.set_state(old_state);
                }
            });
        }
    }
}
