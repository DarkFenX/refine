use super::changed_states::ChangedStates;
use crate::{
    CmdResps, FitId, FitIdBr, ItemId, ItemIdBr, ModuleState,
    err::BrResolveError,
    misc::BrResolveInfallible,
    stats::{
        FitStatsOptionsGen, FitStatsResp, ItemStatsOptionsGen,
        exec_shared::{extend_stats_for_passed_items, get_stats_for_items_in_overrides},
        item::ItemStatsOptionsResolved,
    },
    util::{AssignCompact, OvrdCompact, OvrdMapHeavy},
};

// Core commands
pub type FitStatsCmd = FitStatsCmdGen<FitId, ItemId>;
pub type FitStatsCmdBr = FitStatsCmdGen<FitIdBr, ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitStatsCmdGen<F, I> {
    #[cfg_attr(feature = "serde", serde(default))]
    fit_options: FitStatsOptionsGen<F, I>,
    #[cfg_attr(feature = "serde", serde(default))]
    item_options: OvrdCompact<I, ItemStatsOptionsGen<F, I>>,
    #[cfg_attr(feature = "serde", serde(default))]
    state_change_module: AssignCompact<I, ModuleState>,
}
const impl<F, I> Default for FitStatsCmdGen<F, I> {
    fn default() -> Self {
        Self {
            fit_options: Default::default(),
            item_options: Default::default(),
            state_change_module: Default::default(),
        }
    }
}

// Extra context commands
pub type FitStatsCmdCtxFit = FitStatsCmdCtxFitGen<FitId, ItemId>;
pub type FitStatsCmdCtxFitBr = FitStatsCmdCtxFitGen<FitIdBr, ItemIdBr>;

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitStatsCmdCtxFitGen<F, I> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: FitStatsCmdGen<F, I>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<F, I> FitStatsCmdGen<F, I> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_fit(mut self, options: FitStatsOptionsGen<F, I>) -> Self
    where
        F: [const] std::marker::Destruct,
        I: [const] std::marker::Destruct,
    {
        self.fit_options = options;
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
    /// Modules of the fit with passed IDs are switched to the state before stats are calculated,
    /// and are put back after that. IDs of anything else are ignored.
    pub fn with_state_change_module(mut self, state: ModuleState, item_ids: impl IntoIterator<Item = I>) -> Self {
        self.state_change_module.add(state, item_ids);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitStatsCmdBr {
    pub(in crate::stats) const fn into_ctx_fit_br(self, fit_id: impl [const] Into<FitIdBr>) -> FitStatsCmdCtxFitBr {
        FitStatsCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitStatsCmdBr {
    pub(super) fn br_resolve(self, resps: &CmdResps) -> FitStatsCmd {
        FitStatsCmd {
            fit_options: self.fit_options.br_resolve_infallible(resps),
            item_options: self.item_options.br_resolve(resps),
            state_change_module: self.state_change_module.br_resolve(resps),
        }
    }
}

impl FitStatsCmdCtxFitBr {
    pub(in crate::stats) fn br_resolve(self, resps: &CmdResps) -> Result<FitStatsCmdCtxFit, BrResolveError> {
        Ok(FitStatsCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core.br_resolve(resps),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitStatsCmd {
    pub(crate) fn execute(self, core_fit: &mut rc::Fit) -> FitStatsResp {
        let changed_states = ChangedStates::switch(core_fit, self.state_change_module);
        let item_options: OvrdMapHeavy<_, ItemStatsOptionsResolved> =
            OvrdMapHeavy::from_compact_with_conversion(self.item_options);
        let mut core_fit_stats = core_fit.stats();
        let items = match item_options.get_default().is_any_stat_requested() {
            true => {
                let mut stats = Vec::new();
                extend_stats_for_passed_items(core_fit_stats.iter_items(), &item_options, &mut stats);
                stats
            }
            false => get_stats_for_items_in_overrides(&mut core_fit_stats, &item_options),
        };
        let fit = self.fit_options.stat_resolve().execute(&mut core_fit_stats);
        changed_states.restore(core_fit);
        FitStatsResp { fit, items }
    }
}
impl FitStatsCmdCtxFit {
    pub(in crate::stats) fn execute(self, core_sol: &mut rc::Sol) -> Result<FitStatsResp, FitGetFitStatsError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetFitStatsError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
}
