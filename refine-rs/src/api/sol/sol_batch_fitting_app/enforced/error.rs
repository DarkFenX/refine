use super::{super::stats_builder::StatsCmdsError, batch::FIX_LIMIT};
use crate::{ctl::err::SolChangeEnumError, err::BrResolveError};

#[derive(Debug, thiserror::Error)]
pub enum SolFittingAppEnforcedError<E>
where
    E: std::error::Error,
{
    #[error("control command #{0} failed")]
    CtlBrResolve(usize, #[source] BrResolveError),
    #[error("control command #{0} failed")]
    CtlExec(usize, #[source] SolChangeEnumError),
    #[error("validation results are vetoed")]
    ValCheckerVeto(#[source] E),
    #[error("validation fix cycle #{0} command #{1} failed")]
    ValCheckerFixBrResolve(usize, usize, #[source] BrResolveError),
    #[error("validation fix cycle #{0} command #{1} failed")]
    ValCheckerFixExec(usize, usize, #[source] SolChangeEnumError),
    #[error("validation fix attempted more than {} times", FIX_LIMIT)]
    ValCheckerFixLimit,
    #[error("stats command #{0}'s control command #{1} failed")]
    StatsCtlBrResolve(usize, usize, #[source] BrResolveError),
    #[error("stats command #{0}'s control command #{1} failed")]
    StatsCtlExec(usize, usize, #[source] SolChangeEnumError),
}
impl<E> SolFittingAppEnforcedError<E>
where
    E: std::error::Error,
{
    pub(super) fn from_ctl_br_resolve(cmd_idx: usize, br_err: BrResolveError) -> Self {
        Self::CtlBrResolve(cmd_idx, br_err)
    }
    pub(super) fn from_ctl_exec(cmd_idx: usize, ctl_err: SolChangeEnumError) -> Self {
        Self::CtlExec(cmd_idx, ctl_err)
    }
    pub(super) fn from_fix_br_resolve(fix_cycle: usize, cmd_idx: usize, br_err: BrResolveError) -> Self {
        Self::ValCheckerFixBrResolve(fix_cycle, cmd_idx, br_err)
    }
    pub(super) fn from_fix_exec(fix_cycle: usize, cmd_idx: usize, ctl_err: SolChangeEnumError) -> Self {
        Self::ValCheckerFixExec(fix_cycle, cmd_idx, ctl_err)
    }
    pub(super) fn from_stats_exec(stats_err: StatsCmdsError) -> Self {
        match stats_err {
            StatsCmdsError::CtlBrResolve(stats_idx, ctl_idx, br_err) => {
                Self::StatsCtlBrResolve(stats_idx, ctl_idx, br_err)
            }
            StatsCmdsError::CtlExec(stats_idx, ctl_idx, ctl_err) => Self::StatsCtlExec(stats_idx, ctl_idx, ctl_err),
        }
    }
}
