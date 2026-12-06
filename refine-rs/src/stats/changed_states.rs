use rc::{ItemCommon, Lender};

use crate::{
    ItemId, ModRack, ModuleState,
    util::{AssignCompact, RMap},
};

pub(in crate::stats) struct ChangedStates {
    modules: RMap<ItemId, ModuleState>,
}
impl ChangedStates {
    pub(in crate::stats) fn switch<S>(scope: &mut S, module_states: AssignCompact<ItemId, ModuleState>) -> Self
    where
        S: ModuleScope + ?Sized,
    {
        let mut old_states = Self {
            modules: RMap::default(),
        };
        if module_states.is_empty() {
            return old_states;
        }
        let new_states = module_states.into_map();
        scope.for_each_module(&new_states, &mut |core_module: &mut rc::Module, state: ModuleState| {
            let old_state = core_module.get_state();
            if old_state != state {
                old_states.modules.insert(core_module.get_item_id(), old_state);
                core_module.set_state(state);
            }
        });
        old_states
    }
    pub(in crate::stats) fn restore<S>(self, scope: &mut S)
    where
        S: ModuleScope + ?Sized,
    {
        if self.modules.is_empty() {
            return;
        }
        scope.for_each_module(
            &self.modules,
            &mut |core_module: &mut rc::Module, old_state: ModuleState| {
                core_module.set_state(old_state);
            },
        );
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Scope traits
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::stats) trait ModuleScope {
    /// Calls the function for every module of the scope which is in the map, with its value.
    fn for_each_module<F>(&mut self, states: &RMap<ItemId, ModuleState>, func: &mut F)
    where
        F: FnMut(&mut rc::Module, ModuleState);
}
impl ModuleScope for rc::Sol {
    fn for_each_module<F>(&mut self, states: &RMap<ItemId, ModuleState>, func: &mut F)
    where
        F: FnMut(&mut rc::Module, ModuleState),
    {
        // Everything belongs to a solar system, so modules are looked up, not searched for
        for (item_id, &state) in states.iter() {
            if let Ok(mut core_module) = self.get_module(item_id) {
                func(&mut core_module, state);
            }
        }
    }
}
impl ModuleScope for rc::Fleet<'_> {
    fn for_each_module<F>(&mut self, states: &RMap<ItemId, ModuleState>, func: &mut F)
    where
        F: FnMut(&mut rc::Module, ModuleState),
    {
        self.iter_fits()
            .for_each(|mut core_fit| core_fit.for_each_module(states, func));
    }
}
impl ModuleScope for rc::Fit<'_> {
    fn for_each_module<F>(&mut self, states: &RMap<ItemId, ModuleState>, func: &mut F)
    where
        F: FnMut(&mut rc::Module, ModuleState),
    {
        for rack in [ModRack::High, ModRack::Mid, ModRack::Low] {
            self.iter_modules(rack).for_each(|mut core_module| {
                if let Some(&state) = states.get(&core_module.get_item_id()) {
                    func(&mut core_module, state);
                }
            });
        }
    }
}
