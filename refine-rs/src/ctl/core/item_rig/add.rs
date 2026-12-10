use crate::{
    AddMode, CmdResps, EffectId, EffectMode, FitId, FitIdBr, ItemTypeId,
    ctl::{AddedItemIdsResp, core::shared::EffectModes},
    err::BrResolveError,
};

// Core commands
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Clone)]
pub struct RigAddCmd {
    add_mode: AddMode,
    type_id: ItemTypeId,
    state: Option<bool> = None,
    #[cfg_attr(feature = "serde", serde(default))]
    effect_modes: EffectModes = EffectModes::new(),
}

// Extra context commands
pub type RigAddCmdCtxFit = RigAddCmdCtxFitGen<FitId>;
pub type RigAddCmdCtxFitBr = RigAddCmdCtxFitGen<FitIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct RigAddCmdCtxFitGen<F> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: RigAddCmd,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RigAddCmd {
    pub const fn new(add_mode: AddMode, type_id: ItemTypeId) -> Self {
        Self { add_mode, type_id, .. }
    }
    pub const fn with_state(mut self, state: bool) -> Self {
        self.state = Some(state);
        self
    }
    pub fn with_effect_modes(mut self, effect_modes: impl IntoIterator<Item = (EffectId, EffectMode)>) -> Self {
        self.effect_modes.extend(effect_modes);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RigAddCmd {
    pub(in crate::ctl) const fn into_ctx_fit(self, fit_id: FitId) -> RigAddCmdCtxFit {
        RigAddCmdCtxFit { fit_id, core: self }
    }
    pub(in crate::ctl) const fn into_ctx_fit_br(self, fit_id: impl [const] Into<FitIdBr>) -> RigAddCmdCtxFitBr {
        RigAddCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RigAddCmdCtxFitBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<RigAddCmdCtxFit, BrResolveError> {
        Ok(RigAddCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RigAddCmd {
    pub(in crate::ctl) fn execute(self, core_fit: &mut rc::Fit) -> Result<AddedItemIdsResp, RigAddError> {
        let Self {
            add_mode,
            type_id,
            state,
            effect_modes,
        } = self;
        let mut core_rig = core_fit.add_rig(add_mode, type_id)?;
        if let Some(state) = state {
            core_rig.set_state(state);
        }
        effect_modes.apply(&mut core_rig);
        Ok(AddedItemIdsResp::from_core_rig(core_rig))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum RigAddError {
    #[error(transparent)]
    RigAdd(#[from] crate::err::core::RigAddError),
}

impl RigAddCmdCtxFit {
    pub(in crate::ctl) fn execute(self, core_sol: &mut rc::Sol) -> Result<AddedItemIdsResp, FitGetRigAddError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit)?)
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetRigAddError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
    #[error(transparent)]
    RigAdd(crate::err::core::RigAddError),
}
impl From<RigAddError> for FitGetRigAddError {
    fn from(err: RigAddError) -> Self {
        match err {
            RigAddError::RigAdd(inner) => Self::RigAdd(inner),
        }
    }
}
