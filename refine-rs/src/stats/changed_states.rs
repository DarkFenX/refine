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
        S: ModuleScope,
    {
        let mut old_states = Self {
            modules: RMap::default(),
        };
        if module_states.is_empty() {
            return old_states;
        }
        let new_states = module_states.into_map();
        scope.for_each_module(&mut |core_module: &mut rc::Module| {
            let item_id = core_module.get_item_id();
            if let Some(&state) = new_states.get(&item_id) {
                let old_state = core_module.get_state();
                if old_state != state {
                    old_states.modules.insert(item_id, old_state);
                    core_module.set_state(state);
                }
            }
        });
        old_states
    }
    pub(in crate::stats) fn restore<S>(self, scope: &mut S)
    where
        S: ModuleScope,
    {
        if self.modules.is_empty() {
            return;
        }
        scope.for_each_module(&mut |core_module: &mut rc::Module| {
            if let Some(&old_state) = self.modules.get(&core_module.get_item_id()) {
                core_module.set_state(old_state);
            }
        });
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Scope traits
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::stats) trait ModuleScope {
    fn for_each_module<F>(&mut self, func: &mut F)
    where
        F: FnMut(&mut rc::Module);
}
impl ModuleScope for rc::Fit<'_> {
    fn for_each_module<F>(&mut self, func: &mut F)
    where
        F: FnMut(&mut rc::Module),
    {
        for rack in [ModRack::High, ModRack::Mid, ModRack::Low] {
            self.iter_modules(rack)
                .for_each(|mut core_module| func(&mut core_module));
        }
    }
}
impl ModuleScope for rc::Fleet<'_> {
    fn for_each_module<F>(&mut self, func: &mut F)
    where
        F: FnMut(&mut rc::Module),
    {
        self.iter_fits().for_each(|mut core_fit| core_fit.for_each_module(func));
    }
}
