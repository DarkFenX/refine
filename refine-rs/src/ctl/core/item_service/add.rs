use crate::{
    AddMode, CmdResps, EffectId, EffectMode, FitId, FitIdBr, ItemTypeId, ServiceState,
    ctl::{AddedItemIdsResp, core::shared::EffectModes},
    err::BrResolveError,
};

// Core commands
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Clone)]
pub struct ServiceAddCmd {
    add_mode: AddMode,
    type_id: ItemTypeId,
    state: ServiceState,
    #[cfg_attr(feature = "serde", serde(default))]
    effect_modes: EffectModes = EffectModes::new(),
}

// Extra context commands
pub type ServiceAddCmdCtxFit = ServiceAddCmdCtxFitGen<FitId>;
pub type ServiceAddCmdCtxFitBr = ServiceAddCmdCtxFitGen<FitIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct ServiceAddCmdCtxFitGen<F> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: ServiceAddCmd,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ServiceAddCmd {
    pub const fn new(add_mode: AddMode, type_id: ItemTypeId, state: ServiceState) -> Self {
        Self {
            add_mode,
            type_id,
            state,
            ..
        }
    }
    pub fn with_effect_modes(mut self, effect_modes: impl IntoIterator<Item = (EffectId, EffectMode)>) -> Self {
        self.effect_modes.extend(effect_modes);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ServiceAddCmd {
    pub(in crate::ctl) const fn into_ctx_fit(self, fit_id: FitId) -> ServiceAddCmdCtxFit {
        ServiceAddCmdCtxFit { fit_id, core: self }
    }
    pub(in crate::ctl) const fn into_ctx_fit_br(self, fit_id: impl [const] Into<FitIdBr>) -> ServiceAddCmdCtxFitBr {
        ServiceAddCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ServiceAddCmdCtxFitBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<ServiceAddCmdCtxFit, BrResolveError> {
        Ok(ServiceAddCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ServiceAddCmd {
    pub(in crate::ctl) fn execute(self, core_fit: &mut rc::Fit) -> Result<AddedItemIdsResp, ServiceAddError> {
        let Self {
            add_mode,
            type_id,
            state,
            effect_modes,
        } = self;
        let mut core_service = core_fit.add_service(add_mode, type_id, state)?;
        effect_modes.apply(&mut core_service);
        Ok(AddedItemIdsResp::from_core_service(core_service))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum ServiceAddError {
    #[error(transparent)]
    ServiceAdd(#[from] crate::err::core::ServiceAddError),
}

impl ServiceAddCmdCtxFit {
    pub(in crate::ctl) fn execute(self, core_sol: &mut rc::Sol) -> Result<AddedItemIdsResp, FitGetServiceAddError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit)?)
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetServiceAddError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
    #[error(transparent)]
    ServiceAdd(crate::err::core::ServiceAddError),
}
impl From<ServiceAddError> for FitGetServiceAddError {
    fn from(err: ServiceAddError) -> Self {
        match err {
            ServiceAddError::ServiceAdd(inner) => Self::ServiceAdd(inner),
        }
    }
}
