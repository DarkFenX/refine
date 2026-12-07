use crate::{
    CmdResps, FitId, FitIdBr, FleetId, FleetIdBr, ItemId, ItemIdBr, ModuleState,
    stats::{
        FitStatsOptionsGen, FleetStatsOptionsGen, ItemStatsOptionsGen, SolStatsResp,
        exec_shared::{
            extend_stats_for_passed_items, get_stats_for_fits_in_overrides, get_stats_for_fleets_in_overrides,
            get_stats_for_items_in_overrides, get_stats_for_passed_fits, get_stats_for_passed_fleets,
            switch_module_states,
        },
        fit::FitStatsOptionsResolved,
        fleet::FleetStatsOptionsResolved,
        item::ItemStatsOptionsResolved,
    },
    util::{AssignCompact, OvrdCompact, OvrdMapHeavy},
};

// Core commands
pub type SolStatsCmd = SolStatsCmdGen<FleetId, FitId, ItemId>;
pub type SolStatsCmdBr = SolStatsCmdGen<FleetIdBr, FitIdBr, ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "L: serde::Deserialize<'de>, F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct SolStatsCmdGen<L, F, I> {
    #[cfg_attr(feature = "serde", serde(default))]
    fleet_options: OvrdCompact<L, FleetStatsOptionsGen<I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    fit_options: OvrdCompact<F, FitStatsOptionsGen<F, I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    item_options: OvrdCompact<I, ItemStatsOptionsGen<F, I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    state_change_module: AssignCompact<I, ModuleState>,
}
const impl<L, F, I> Default for SolStatsCmdGen<L, F, I> {
    fn default() -> Self {
        Self {
            fleet_options: Default::default(),
            fit_options: Default::default(),
            item_options: Default::default(),
            state_change_module: Default::default(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<L, F, I> SolStatsCmdGen<L, F, I> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_fleet_default(mut self, options: FleetStatsOptionsGen<I>) -> Self
    where
        I: [const] std::marker::Destruct,
    {
        self.fleet_options.set_default(options);
        self
    }
    pub fn with_fleet_overrides(
        mut self,
        options: FleetStatsOptionsGen<I>,
        fleet_ids: impl IntoIterator<Item = L>,
    ) -> Self {
        self.fleet_options.add_overrides(options, fleet_ids);
        self
    }
    pub const fn with_fit_default(mut self, options: FitStatsOptionsGen<F, I>) -> Self
    where
        F: [const] std::marker::Destruct,
        I: [const] std::marker::Destruct,
    {
        self.fit_options.set_default(options);
        self
    }
    pub fn with_fit_overrides(
        mut self,
        options: FitStatsOptionsGen<F, I>,
        fit_ids: impl IntoIterator<Item = F>,
    ) -> Self {
        self.fit_options.add_overrides(options, fit_ids);
        self
    }
    pub const fn with_item_default(mut self, options: ItemStatsOptionsGen<F, I>) -> Self
    where
        F: [const] std::marker::Destruct,
        I: [const] std::marker::Destruct,
    {
        self.item_options.set_default(options);
        self
    }
    pub fn with_item_overrides(
        mut self,
        options: ItemStatsOptionsGen<F, I>,
        item_ids: impl IntoIterator<Item = I>,
    ) -> Self {
        self.item_options.add_overrides(options, item_ids);
        self
    }
    /// Modules with passed IDs are switched to the state before stats are calculated, and are put
    /// back after that. IDs of anything else are ignored.
    pub fn with_state_change_module(mut self, state: ModuleState, item_ids: impl IntoIterator<Item = I>) -> Self {
        self.state_change_module.add(state, item_ids);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolStatsCmdBr {
    pub(crate) fn br_resolve(self, resps: &CmdResps) -> SolStatsCmd {
        SolStatsCmd {
            fleet_options: self.fleet_options.br_resolve(resps),
            fit_options: self.fit_options.br_resolve(resps),
            item_options: self.item_options.br_resolve(resps),
            state_change_module: self.state_change_module.br_resolve(resps),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolStatsCmd {
    pub(crate) fn execute(self, core_sol: &mut rc::Sol) -> SolStatsResp {
        // Avoid transactions when they are not necessary
        if self.state_change_module.is_empty() {
            return self.execute_as_is(core_sol);
        }
        let mut core_tx = core_sol.begin_tx();
        switch_module_states(&mut *core_tx, &self.state_change_module);
        let resp = self.execute_as_is(&mut core_tx);
        core_tx.rollback();
        resp
    }
    fn execute_as_is(self, core_sol: &mut rc::Sol) -> SolStatsResp {
        let fleet_options: OvrdMapHeavy<_, FleetStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.fleet_options);
        let fit_options: OvrdMapHeavy<_, FitStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.fit_options);
        let item_options: OvrdMapHeavy<_, ItemStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.item_options);
        let mut core_sol_stats = core_sol.stats();
        // Everything in a solar system belongs to it, so overridden entities need no membership
        // check - unlike with fit and fleet commands
        let fleets = match fleet_options.get_default().is_any_stat_requested() {
            true => get_stats_for_passed_fleets(core_sol_stats.iter_fleets(), &fleet_options),
            false => get_stats_for_fleets_in_overrides(&mut core_sol_stats, &fleet_options),
        };
        let fits = match fit_options.get_default().is_any_stat_requested() {
            true => get_stats_for_passed_fits(core_sol_stats.iter_fits(), &fit_options),
            false => get_stats_for_fits_in_overrides(&mut core_sol_stats, &fit_options),
        };
        let items = match item_options.get_default().is_any_stat_requested() {
            true => {
                let mut stats = Vec::new();
                extend_stats_for_passed_items(core_sol_stats.iter_items(), &item_options, &mut stats);
                stats
            }
            false => get_stats_for_items_in_overrides(&mut core_sol_stats, &item_options),
        };
        SolStatsResp { fleets, fits, items }
    }
}
