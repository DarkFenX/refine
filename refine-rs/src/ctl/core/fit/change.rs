use crate::{
    CmdResps, DpsProfile, FitId, FitIdBr, FitSecStatus, FleetId, FleetIdBr, TriStateField, err::BrResolveError,
};

// Core commands
pub type FitChangeCmd = FitChangeCmdGen<FleetId>;
pub type FitChangeCmdBr = FitChangeCmdGen<FleetIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "L: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitChangeCmdGen<L> {
    #[cfg_attr(feature = "serde", serde(default))]
    fleet_id: TriStateField<L>,
    sec_status: Option<FitSecStatus>,
    #[cfg_attr(feature = "serde", serde(default))]
    reactive_incoming_dps: TriStateField<DpsProfile>,
}
const impl<L> Default for FitChangeCmdGen<L> {
    fn default() -> Self {
        Self {
            fleet_id: Default::default(),
            sec_status: Default::default(),
            reactive_incoming_dps: Default::default(),
        }
    }
}

// Extra context commands
pub type FitChangeCmdCtxFit = FitChangeCmdCtxFitGen<FleetId, FitId>;
pub type FitChangeCmdCtxFitBr = FitChangeCmdCtxFitGen<FleetIdBr, FitIdBr>;

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "L: serde::Deserialize<'de>, F: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitChangeCmdCtxFitGen<L, F> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: FitChangeCmdGen<L>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<L> FitChangeCmdGen<L> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_fleet_id(mut self, fleet_id: Option<L>) -> Self
    where
        L: [const] std::marker::Destruct,
    {
        self.fleet_id = fleet_id.into();
        self
    }
    pub const fn with_sec_status(mut self, sec_status: FitSecStatus) -> Self {
        self.sec_status = Some(sec_status);
        self
    }
    pub const fn with_reactive_incoming_dps(mut self, reactive_incoming_dps: Option<DpsProfile>) -> Self {
        self.reactive_incoming_dps = reactive_incoming_dps.into();
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitChangeCmd {
    pub(in crate::ctl) const fn into_ctx_fit(self, fit_id: FitId) -> FitChangeCmdCtxFit {
        FitChangeCmdCtxFit { fit_id, core: self }
    }
}
impl FitChangeCmdBr {
    pub(in crate::ctl) const fn into_ctx_fit_br(self, fit_id: impl [const] Into<FitIdBr>) -> FitChangeCmdCtxFitBr {
        FitChangeCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitChangeCmdBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<FitChangeCmd, BrResolveError> {
        Ok(FitChangeCmd {
            sec_status: self.sec_status,
            reactive_incoming_dps: self.reactive_incoming_dps,
            fleet_id: match self.fleet_id {
                TriStateField::Value(fleet_id) => TriStateField::Value(resps.resolve_fleet_id(fleet_id)?),
                TriStateField::None => TriStateField::None,
                TriStateField::Absent => TriStateField::Absent,
            },
        })
    }
}

impl FitChangeCmdCtxFitBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<FitChangeCmdCtxFit, BrResolveError> {
        Ok(FitChangeCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core.br_resolve(resps)?,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitChangeCmd {
    pub(in crate::ctl) fn execute(self, core_fit: &mut rc::Fit) -> Result<(), FitChangeError> {
        let Self {
            fleet_id,
            sec_status,
            reactive_incoming_dps,
        } = self;
        match fleet_id {
            TriStateField::Value(fleet_id) => core_fit.set_fleet(Some(&fleet_id))?,
            TriStateField::None => core_fit.set_fleet(None)?,
            TriStateField::Absent => (),
        }
        if let Some(sec_status) = sec_status {
            core_fit.set_sec_status(sec_status);
        }
        match reactive_incoming_dps {
            TriStateField::Value(reactive_incoming_dps) => {
                core_fit.set_reactive_incoming_dps(Some(reactive_incoming_dps))
            }
            TriStateField::None => core_fit.set_reactive_incoming_dps(None),
            TriStateField::Absent => (),
        }
        Ok(())
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitChangeError {
    #[error("failed to set fleet")]
    FleetSet(#[from] crate::err::core::FitFleetSetError),
}

impl FitChangeCmdCtxFit {
    pub(in crate::ctl) fn execute(self, core_sol: &mut rc::Sol) -> Result<(), FitGetFitChangeError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit)?)
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetFitChangeError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
    #[error("failed to set fleet")]
    FleetSet(#[source] crate::err::core::FitFleetSetError),
}
impl From<FitChangeError> for FitGetFitChangeError {
    fn from(err: FitChangeError) -> Self {
        match err {
            FitChangeError::FleetSet(inner) => Self::FleetSet(inner),
        }
    }
}
