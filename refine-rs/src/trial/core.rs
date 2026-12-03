use super::{current_fails::add_fails_to_kfs, changed_states::ChangedStates};
use crate::{
    CmdResps, FitId, FitIdBr, ItemId, ItemIdBr, ItemTypeId, MinionState, ModuleState,
    err::BrResolveError,
    trial::{FitTryItemsResp, TryMaxCount},
    val::ValOptions,
};

// Core commands
pub type FitTryItemsCmd = FitTryItemsCmdGen<ItemId>;
pub type FitTryItemsCmdBr = FitTryItemsCmdGen<ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitTryItemsCmdGen<I> {
    type_ids: Vec<ItemTypeId>,
    #[cfg_attr(feature = "serde", serde(default))]
    max_count: TryMaxCount,
    #[cfg_attr(feature = "serde", serde(default))]
    val_options: ValOptions<I>,
    #[cfg_attr(feature = "serde", serde(default))]
    ignore_current_fails: bool,
    #[cfg_attr(feature = "serde", serde(default = "custom_serde::state_add_module_max_default"))]
    state_add_module_max: ModuleState,
    #[cfg_attr(feature = "serde", serde(default = "custom_serde::state_add_drone_default"))]
    state_add_drone: MinionState,
    #[cfg_attr(feature = "serde", serde(default = "custom_serde::state_add_fighter_default"))]
    state_add_fighter: MinionState,
    #[cfg_attr(feature = "serde", serde(default))]
    state_change_drone: Option<MinionState>,
    #[cfg_attr(feature = "serde", serde(default))]
    state_change_fighter: Option<MinionState>,
}
const impl<I> Default for FitTryItemsCmdGen<I> {
    fn default() -> Self {
        Self {
            type_ids: Default::default(),
            max_count: Default::default(),
            val_options: Default::default(),
            ignore_current_fails: Default::default(),
            state_add_module_max: rc::TryItemAddStates::new().get_module_max(),
            state_add_drone: rc::TryItemAddStates::new().get_drone(),
            state_add_fighter: rc::TryItemAddStates::new().get_fighter(),
            state_change_drone: Default::default(),
            state_change_fighter: Default::default(),
        }
    }
}

// Extra context commands
pub type FitTryItemsCmdCtxFit = FitTryItemsCmdCtxFitGen<FitId, ItemId>;
pub type FitTryItemsCmdCtxFitBr = FitTryItemsCmdCtxFitGen<FitIdBr, ItemIdBr>;

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitTryItemsCmdCtxFitGen<F, I> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: FitTryItemsCmdGen<I>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> FitTryItemsCmdGen<I> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub fn with_type_ids(mut self, type_ids: impl IntoIterator<Item = ItemTypeId>) -> Self {
        self.type_ids.extend(type_ids);
        self
    }
    /// Items of each type are tried one after another up to this count. A type reported with the
    /// max count might fit more.
    pub const fn with_max_count(mut self, max_count: TryMaxCount) -> Self {
        self.max_count = max_count;
        self
    }
    pub const fn with_val_options(mut self, val_options: ValOptions<I>) -> Self
    where
        I: [const] std::marker::Destruct,
    {
        self.val_options = val_options;
        self
    }
    /// Items which fail validations before items are tried become known failures of those
    /// validations, so that only failures of tried items count.
    pub const fn with_ignore_current_fails(mut self, ignore_current_fails: bool) -> Self {
        self.ignore_current_fails = ignore_current_fails;
        self
    }
    /// A tried module is added in the max state of its type, but not in a state higher than this
    /// one.
    pub const fn with_state_add_module_max(mut self, state: ModuleState) -> Self {
        self.state_add_module_max = state;
        self
    }
    /// State tried drones are added in.
    pub const fn with_state_add_drone(mut self, state: MinionState) -> Self {
        self.state_add_drone = state;
        self
    }
    /// State tried fighters are added in.
    pub const fn with_state_add_fighter(mut self, state: MinionState) -> Self {
        self.state_add_fighter = state;
        self
    }
    /// Drones of the fit are switched to this state before anything else is done, and are put back
    /// after the items are tried.
    pub const fn with_state_change_drone(mut self, state: MinionState) -> Self {
        self.state_change_drone = Some(state);
        self
    }
    /// Fighters of the fit are switched to this state before anything else is done, and are put
    /// back after the items are tried.
    pub const fn with_state_change_fighter(mut self, state: MinionState) -> Self {
        self.state_change_fighter = Some(state);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitTryItemsCmdBr {
    pub(in crate::trial) const fn into_ctx_item_br(self, fit_id: impl [const] Into<FitIdBr>) -> FitTryItemsCmdCtxFitBr {
        FitTryItemsCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitTryItemsCmdBr {
    pub(in crate::trial) fn br_resolve(self, resps: &CmdResps) -> FitTryItemsCmd {
        FitTryItemsCmd {
            val_options: self
                .val_options
                .filter_map_item_ids(|item_id_br| resps.resolve_item_id(item_id_br).ok()),
            ignore_current_fails: self.ignore_current_fails,
            max_count: self.max_count,
            state_add_module_max: self.state_add_module_max,
            state_add_drone: self.state_add_drone,
            state_add_fighter: self.state_add_fighter,
            state_change_drone: self.state_change_drone,
            state_change_fighter: self.state_change_fighter,
            type_ids: self.type_ids,
        }
    }
}

impl FitTryItemsCmdCtxFitBr {
    pub(in crate::trial) fn br_resolve(self, resps: &CmdResps) -> Result<FitTryItemsCmdCtxFit, BrResolveError> {
        Ok(FitTryItemsCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core.br_resolve(resps),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitTryItemsCmd {
    pub(crate) fn execute(self, core_fit: &mut rc::Fit) -> FitTryItemsResp {
        // Current fails are those of the fit items are tried on, so the states are switched first
        let changed_states = ChangedStates::switch(core_fit, self.state_change_drone, self.state_change_fighter);
        let mut val_options = self.val_options;
        if self.ignore_current_fails {
            let val_result = core_fit.validate_verbose(&val_options);
            add_fails_to_kfs(&mut val_options, &val_result);
        }
        let add_states = rc::TryItemAddStates::new()
            .with_module_max(self.state_add_module_max)
            .with_drone(self.state_add_drone)
            .with_fighter(self.state_add_fighter);
        let counts = core_fit.try_items(&self.type_ids, self.max_count, add_states, &val_options);
        changed_states.restore(core_fit);
        FitTryItemsResp { counts }
    }
}

impl FitTryItemsCmdCtxFit {
    pub(in crate::trial) fn execute(self, core_sol: &mut rc::Sol) -> Result<FitTryItemsResp, FitGetFitTryItemsError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetFitTryItemsError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
mod custom_serde {
    use crate::{MinionState, ModuleState};

    pub(super) fn state_add_module_max_default() -> ModuleState {
        rc::TryItemAddStates::default().get_module_max()
    }
    pub(super) fn state_add_drone_default() -> MinionState {
        rc::TryItemAddStates::default().get_drone()
    }
    pub(super) fn state_add_fighter_default() -> MinionState {
        rc::TryItemAddStates::default().get_fighter()
    }
}
