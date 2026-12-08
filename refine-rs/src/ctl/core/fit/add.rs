use crate::{CmdResps, DpsProfile, FitSecStatus, FleetId, FleetIdBr, ctl::AddedFitIdResp, err::BrResolveError};

// Core commands
pub type FitAddCmd = FitAddCmdGen<FleetId>;
pub type FitAddCmdBr = FitAddCmdGen<FleetIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "L: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct FitAddCmdGen<L> {
    fleet_id: Option<L>,
    sec_status: Option<FitSecStatus>,
    reactive_incoming_dps: Option<DpsProfile>,
}
const impl<L> Default for FitAddCmdGen<L> {
    fn default() -> Self {
        Self {
            fleet_id: Default::default(),
            sec_status: Default::default(),
            reactive_incoming_dps: Default::default(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<L> FitAddCmdGen<L> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_fleet_id(mut self, fleet_id: L) -> Self
    where
        L: [const] std::marker::Destruct,
    {
        self.fleet_id = Some(fleet_id);
        self
    }
    pub const fn with_sec_status(mut self, sec_status: FitSecStatus) -> Self {
        self.sec_status = Some(sec_status);
        self
    }
    pub const fn with_reactive_incoming_dps(mut self, reactive_incoming_dps: DpsProfile) -> Self {
        self.reactive_incoming_dps = Some(reactive_incoming_dps);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitAddCmdBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<FitAddCmd, BrResolveError> {
        Ok(FitAddCmd {
            sec_status: self.sec_status,
            reactive_incoming_dps: self.reactive_incoming_dps,
            fleet_id: match self.fleet_id {
                Some(fleet_id) => Some(resps.resolve_fleet_id(fleet_id)?),
                None => None,
            },
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitAddCmd {
    pub(crate) fn execute(self, core_sol: &mut rc::Sol) -> Result<AddedFitIdResp, FitAddError> {
        let Self {
            fleet_id,
            sec_status,
            reactive_incoming_dps,
        } = self;
        let mut core_fit = core_sol.add_fit();
        if let Some(fleet_id) = fleet_id {
            core_fit.set_fleet(Some(&fleet_id))?;
        }
        if let Some(sec_status) = sec_status {
            core_fit.set_sec_status(sec_status);
        }
        if let Some(reactive_incoming_dps) = reactive_incoming_dps {
            core_fit.set_reactive_incoming_dps(Some(reactive_incoming_dps));
        }
        Ok(AddedFitIdResp::from_core_fit(core_fit))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitAddError {
    #[error("failed to set fleet")]
    FleetSet(#[from] crate::err::core::FitFleetSetError),
}
