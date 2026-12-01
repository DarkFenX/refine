use super::current_fails::add_fails_to_kfs;
use crate::{CmdResps, FitId, FitIdBr, ItemId, ItemIdBr, ItemTypeId, err::BrResolveError, val::ValOptions};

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
    #[cfg_attr(feature = "serde", serde(default))]
    val_options: ValOptions<I>,
    #[cfg_attr(feature = "serde", serde(default))]
    ignore_current_fails: bool,
    type_ids: Vec<ItemTypeId>,
}
const impl<I> Default for FitTryItemsCmdGen<I> {
    fn default() -> Self {
        Self {
            val_options: Default::default(),
            ignore_current_fails: Default::default(),
            type_ids: Default::default(),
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
    pub fn with_type_ids(mut self, type_ids: impl IntoIterator<Item = ItemTypeId>) -> Self {
        self.type_ids.extend(type_ids);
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
    pub(crate) fn execute(self, core_fit: &mut rc::Fit) -> Vec<ItemTypeId> {
        let mut val_options = self.val_options;
        if self.ignore_current_fails {
            let val_result = core_fit.validate_verbose(&val_options);
            add_fails_to_kfs(&mut val_options, &val_result);
        }
        core_fit.try_items(&self.type_ids, &val_options)
    }
}

impl FitTryItemsCmdCtxFit {
    pub(in crate::trial) fn execute(self, core_sol: &mut rc::Sol) -> Result<Vec<ItemTypeId>, FitGetFitTryItemsError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetFitTryItemsError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
}
