use rc::Lender;

use crate::{
    CmdResps, FitId, FitIdBr, FleetId, FleetIdBr, ItemId, ItemIdBr, ModuleState,
    err::BrResolveError,
    misc::BrResolveInfallible,
    stats::{
        FitStatsOptionsGen, FleetStatsOptionsGen, FleetStatsResp, ItemStatsOptionsGen,
        exec_shared::{
            extend_stats_for_passed_items, get_stats_for_fits_in_overrides, get_stats_for_items_in_overrides,
            get_stats_for_passed_fits, switch_module_states,
        },
        fit::FitStatsOptionsResolved,
        item::ItemStatsOptionsResolved,
    },
    util::{AssignCompact, OvrdCompact, OvrdMapHeavy},
};

// Core commands
pub type FleetStatsCmd = FleetStatsCmdGen<FitId, ItemId>;
pub type FleetStatsCmdBr = FleetStatsCmdGen<FitIdBr, ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FleetStatsCmdGen<F, I> {
    #[cfg_attr(feature = "serde", serde(default))]
    fleet_options: FleetStatsOptionsGen<I>,
    #[cfg_attr(feature = "serde", serde(default))]
    fit_options: OvrdCompact<F, FitStatsOptionsGen<F, I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    item_options: OvrdCompact<I, ItemStatsOptionsGen<F, I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    state_change_module: AssignCompact<I, ModuleState>,
}
const impl<F, I> Default for FleetStatsCmdGen<F, I> {
    fn default() -> Self {
        Self {
            fleet_options: Default::default(),
            fit_options: Default::default(),
            item_options: Default::default(),
            state_change_module: Default::default(),
        }
    }
}

// Extra context commands
pub type FleetStatsCmdCtxFleet = FleetStatsCmdCtxFleetGen<FleetId, FitId, ItemId>;
pub type FleetStatsCmdCtxFleetBr = FleetStatsCmdCtxFleetGen<FleetIdBr, FitIdBr, ItemIdBr>;

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "L: serde::Deserialize<'de>, F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FleetStatsCmdCtxFleetGen<L, F, I> {
    fleet_id: L,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: FleetStatsCmdGen<F, I>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<F, I> FleetStatsCmdGen<F, I> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_fleet(mut self, options: FleetStatsOptionsGen<I>) -> Self
    where
        I: [const] std::marker::Destruct,
    {
        self.fleet_options = options;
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
    /// Modules with passed IDs which belong to fits of the fleet are switched to the state before
    /// stats are calculated, and are put back after that. IDs of anything else are ignored.
    pub fn with_state_change_module(mut self, state: ModuleState, item_ids: impl IntoIterator<Item = I>) -> Self {
        self.state_change_module.add(state, item_ids);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FleetStatsCmdBr {
    pub(in crate::stats) const fn into_ctx_fleet_br(
        self,
        fleet_id: impl [const] Into<FleetIdBr>,
    ) -> FleetStatsCmdCtxFleetBr {
        FleetStatsCmdCtxFleetBr {
            fleet_id: fleet_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FleetStatsCmdBr {
    fn br_resolve(self, resps: &CmdResps) -> FleetStatsCmd {
        FleetStatsCmd {
            fleet_options: self.fleet_options.br_resolve_infallible(resps),
            fit_options: self.fit_options.br_resolve(resps),
            item_options: self.item_options.br_resolve(resps),
            state_change_module: self.state_change_module.br_resolve(resps),
        }
    }
}

impl FleetStatsCmdCtxFleetBr {
    pub(in crate::stats) fn br_resolve(self, resps: &CmdResps) -> Result<FleetStatsCmdCtxFleet, BrResolveError> {
        Ok(FleetStatsCmdCtxFleet {
            fleet_id: resps.resolve_fleet_id(self.fleet_id)?,
            core: self.core.br_resolve(resps),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FleetStatsCmd {
    pub(crate) fn execute(self, core_fleet: &mut rc::Fleet) -> FleetStatsResp {
        // Avoid transactions when they are not necessary
        if self.state_change_module.is_empty() {
            return self.execute_as_is(core_fleet);
        }
        let mut core_tx = core_fleet.begin_tx();
        switch_module_states(&mut *core_tx, &self.state_change_module);
        let resp = self.execute_as_is(&mut core_tx);
        core_tx.rollback();
        resp
    }
    fn execute_as_is(self, core_fleet: &mut rc::Fleet) -> FleetStatsResp {
        let fit_options: OvrdMapHeavy<_, FitStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.fit_options);
        let item_options: OvrdMapHeavy<_, ItemStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.item_options);
        let mut core_fleet_stats = core_fleet.stats();
        let fits = match fit_options.get_default().is_any_stat_requested() {
            true => get_stats_for_passed_fits(core_fleet_stats.iter_fits(), &fit_options),
            false => get_stats_for_fits_in_overrides(&mut core_fleet_stats, &fit_options),
        };
        let items = match item_options.get_default().is_any_stat_requested() {
            true => {
                let mut stats = Vec::new();
                let mut core_fits_stats = core_fleet_stats.iter_fits();
                while let Some(mut core_fit_stats) = core_fits_stats.next() {
                    extend_stats_for_passed_items(core_fit_stats.iter_items(), &item_options, &mut stats);
                }
                stats
            }
            false => get_stats_for_items_in_overrides(&mut core_fleet_stats, &item_options),
        };
        let fleet = self.fleet_options.stat_resolve().execute(&mut core_fleet_stats);
        FleetStatsResp { fleet, fits, items }
    }
}

impl FleetStatsCmdCtxFleet {
    pub(in crate::stats) fn execute(self, core_sol: &mut rc::Sol) -> Result<FleetStatsResp, FleetGetFleetStatsError> {
        let mut core_fleet = core_sol.get_fleet(&self.fleet_id)?;
        Ok(self.core.execute(&mut core_fleet))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FleetGetFleetStatsError {
    #[error(transparent)]
    FleetGet(#[from] crate::err::core::FleetGetError),
}
