use crate::{
    Charge, Count, FitId, ItemCommon, ItemSpoolInfo, ModuleRack, ModuleState, OptionalReload, RackPos, Spool,
    api::ItemSealed,
    sol::SolCore,
    svc::cycle::InfCount,
    ud::{UItemId, UModule, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct Module<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) uid: UItemId,
}
impl<'sol> Module<'sol> {
    pub fn get_fit_id(&self) -> FitId {
        let fit_uid = get_u_module(self.sol, self.uid).get_fit_uid();
        self.sol.u_data.fits.get_ext_id_by_int_id(fit_uid)
    }
    pub fn get_state(&self) -> ModuleState {
        get_u_module(self.sol, self.uid).get_module_state()
    }
    pub fn get_rack(&self) -> ModuleRack {
        get_u_module(self.sol, self.uid).get_rack()
    }
    pub fn get_pos(&self) -> RackPos {
        get_u_module(self.sol, self.uid).get_pos()
    }
    pub fn get_charge(&mut self) -> Option<Charge<'_>> {
        get_u_module(self.sol, self.uid)
            .get_charge_uid()
            .map(|charge_uid| Charge::new(self.sol, charge_uid))
    }
    pub fn get_charge_count(&self) -> Option<Count> {
        get_u_module(self.sol, self.uid).get_charge_count(&self.sol.u_data)
    }
    pub fn get_spool_override(&self) -> Option<Spool> {
        get_u_module(self.sol, self.uid).get_spool_override()
    }
    pub fn get_spool_info_effective(&mut self) -> Option<ItemSpoolInfo> {
        self.sol.svc.get_item_spool_info_effective(&self.sol.u_data, self.uid)
    }
    pub fn get_optional_reload_override(&self) -> Option<OptionalReload> {
        get_u_module(self.sol, self.uid).get_optional_reload_override()
    }
    pub fn get_optional_reload_effective(&self) -> Option<OptionalReload> {
        match get_u_module(self.sol, self.uid).get_r_item_base()?.has_optional_reload {
            true => Some(self.sol.u_data.get_item_optional_reload_resolved(self.uid, None)),
            false => None,
        }
    }
    pub fn get_charged_cycle_count(&mut self) -> Option<Count> {
        let savepoint = self.sol.internal_active_stat_prepare(self.uid);
        self.sol.reuse.cseq_cache.clear();
        let result =
            match self
                .sol
                .svc
                .get_item_charged_cycle_count(&mut self.sol.reuse.cseq_cache, &self.sol.u_data, self.uid)
            {
                Some(InfCount::Count(count)) => Some(count),
                _ => None,
            };
        self.sol.internal_tx_rollback(savepoint);
        result
    }
}
impl<'sol> ItemCommon for Module<'sol> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, uid: UItemId) -> Self {
        Self { sol, uid }
    }
}
impl<'sol> ItemSealed for Module<'sol> {
    fn get_ukey(&self) -> UUnifiedItemKey {
        UUnifiedItemKey::Item(self.uid)
    }
    fn get_sol(&self) -> &SolCore {
        self.sol
    }
    fn get_sol_mut(&mut self) -> &mut SolCore {
        self.sol
    }
}

fn get_u_module(sol: &SolCore, module_uid: UItemId) -> &UModule {
    sol.u_data.items.get(module_uid).dc_module().unwrap()
}
