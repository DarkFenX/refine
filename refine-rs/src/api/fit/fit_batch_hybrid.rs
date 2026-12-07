use crate::{
    CmdResp, CmdResps, Fit,
    ctl::err::FitChangeEnumError,
    err::BrResolveError,
    hyb::{FitHybridCmd, FitHybridCmdBr, FitHybridStep, err::FitHybridError},
    info::err::FitInfoEnumError,
    stats::err::FitStatsEnumError,
    tx::{SavepointCmd, TxEnumCmd, err::TxEnumError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Fit<'_, '_> {
    #[tracing::instrument(name = "fit-hyb", level = "error", skip_all)]
    pub async fn hybrid_batch(&mut self, cmds: Vec<FitHybridCmdBr>) -> Result<CmdResps, FitHybridBatchError> {
        // Variables for move
        let fit_id = self.id;
        self.sol
            .exec_standard(move |core_sol| {
                // Holding mutex on sol - nothing can remove the core fit without consuming the
                // high-level Fit
                let mut core_fit = core_sol.get_fit(&fit_id).unwrap();
                let mut cmd_resps = CmdResps::with_capacity(cmds.len());
                execute_cmds(&mut core_fit, &mut cmds.into_iter(), &mut cmd_resps, 0)?;
                Ok(cmd_resps)
            })
            .await
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FitHybridBatchError {
    #[error("command #{0} failed")]
    BrResolve(usize, #[source] BrResolveError),
    #[error("command #{0} failed")]
    TxExec(usize, #[source] TxEnumError),
    #[error("command #{0} failed")]
    CtlExec(usize, #[source] FitChangeEnumError),
    #[error("command #{0} failed")]
    InfoExec(usize, #[source] FitInfoEnumError),
    #[error("command #{0} failed")]
    StatsExec(usize, #[source] FitStatsEnumError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
// Executes commands until they end, or until a rollback command closes the savepoint the function
// was called for. Recursive, since a transaction borrows what it is started on
fn execute_cmds<I>(
    core_fit: &mut rc::Fit,
    cmds: &mut I,
    cmd_resps: &mut CmdResps,
    savepoints: usize,
) -> Result<(), FitHybridBatchError>
where
    I: Iterator<Item = FitHybridCmdBr>,
{
    let first_index = cmd_resps.len();
    let mut ctl_indices = Vec::new();
    while let Some(cmd) = cmds.next() {
        // Every command gets exactly one response
        let index = cmd_resps.len();
        let step = cmd
            .br_resolve(cmd_resps)
            .map_err(|br_err| FitHybridBatchError::from_br_resolve(index, br_err))?;
        match step {
            FitHybridStep::Cmd(cmd) => {
                if matches!(cmd, FitHybridCmd::Ctl(..)) {
                    ctl_indices.push(index);
                }
                let cmd_resp = cmd
                    .execute(core_fit)
                    .map_err(|exec_err| FitHybridBatchError::from_exec(index, exec_err))?;
                cmd_resps.append(cmd_resp);
            }
            FitHybridStep::Tx(TxEnumCmd::Savepoint(..)) => {
                if savepoints >= SavepointCmd::NESTING_LIMIT {
                    return Err(FitHybridBatchError::TxExec(index, TxEnumError::SavepointLimit));
                }
                cmd_resps.append(CmdResp::NoData);
                let mut core_tx = core_fit.begin_tx();
                execute_cmds(&mut core_tx, cmds, cmd_resps, savepoints + 1)?;
                core_tx.rollback();
            }
            FitHybridStep::Tx(TxEnumCmd::Rollback(..)) => {
                if savepoints == 0 {
                    return Err(FitHybridBatchError::TxExec(index, TxEnumError::NoSavepoint));
                }
                ctl_indices
                    .into_iter()
                    .for_each(|ctl_index| cmd_resps.set_rolled_back(ctl_index));
                cmd_resps.append(CmdResp::NoData);
                return Ok(());
            }
        }
    }
    match savepoints {
        0 => Ok(()),
        // Commands ended with the savepoint still open; it precedes the first command of the call
        _ => Err(FitHybridBatchError::TxExec(first_index - 1, TxEnumError::NoRollback)),
    }
}

impl FitHybridBatchError {
    fn from_br_resolve(cmd_idx: usize, br_err: BrResolveError) -> Self {
        Self::BrResolve(cmd_idx, br_err)
    }
    fn from_exec(cmd_idx: usize, exec_err: FitHybridError) -> Self {
        match exec_err {
            FitHybridError::Ctl(ctl_err) => Self::CtlExec(cmd_idx, ctl_err),
            FitHybridError::Info(info_err) => Self::InfoExec(cmd_idx, info_err),
            FitHybridError::Stats(stats_err) => Self::StatsExec(cmd_idx, stats_err),
        }
    }
}
