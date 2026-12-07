use crate::{
    CmdResp, CmdResps, Sol,
    ctl::err::SolChangeEnumError,
    err::BrResolveError,
    hyb::{SolHybridCmd, SolHybridCmdBr, SolHybridStep, err::SolHybridError},
    info::err::SolInfoEnumError,
    stats::err::SolStatsEnumError,
    svc::SolCtx,
    trial::err::SolTryItemsEnumError,
    tx::{SavepointCmd, TxEnumCmd, err::TxEnumError},
    val::err::SolValEnumError,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol<'_> {
    #[tracing::instrument(name = "sol-hyb", level = "error", skip_all)]
    pub async fn hybrid_batch(&mut self, cmds: Vec<SolHybridCmdBr>) -> Result<CmdResps, SolHybridBatchError> {
        // Variables for move
        let ctx = self.get_ctx();
        self.exec_standard(move |core_sol| {
            let mut cmd_resps = CmdResps::with_capacity(cmds.len());
            execute_cmds(ctx, core_sol, &mut cmds.into_iter(), &mut cmd_resps, 0)?;
            Ok(cmd_resps)
        })
        .await
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SolHybridBatchError {
    #[error("command #{0} failed")]
    BrResolve(usize, #[source] BrResolveError),
    #[error("command #{0} failed")]
    TxExec(usize, #[source] TxEnumError),
    #[error("command #{0} failed")]
    CtlExec(usize, #[source] SolChangeEnumError),
    #[error("command #{0} failed")]
    InfoExec(usize, #[source] SolInfoEnumError),
    #[error("command #{0} failed")]
    StatsExec(usize, #[source] SolStatsEnumError),
    #[error("command #{0} failed")]
    ValExec(usize, #[source] SolValEnumError),
    #[error("command #{0} failed")]
    TryItemsExec(usize, #[source] SolTryItemsEnumError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
// Executes commands until they end, or until a rollback command closes the savepoint the function
// was called for. Recursive, since a transaction borrows what it is started on
fn execute_cmds<I>(
    ctx: SolCtx,
    core_sol: &mut rc::Sol,
    cmds: &mut I,
    cmd_resps: &mut CmdResps,
    savepoints: usize,
) -> Result<(), SolHybridBatchError>
where
    I: Iterator<Item = SolHybridCmdBr>,
{
    let first_index = cmd_resps.len();
    let mut ctl_indices = Vec::new();
    while let Some(cmd) = cmds.next() {
        // Every command gets exactly one response
        let index = cmd_resps.len();
        let step = cmd
            .br_resolve(cmd_resps)
            .map_err(|br_err| SolHybridBatchError::from_br_resolve(index, br_err))?;
        match step {
            SolHybridStep::Cmd(cmd) => {
                if matches!(cmd, SolHybridCmd::Ctl(..)) {
                    ctl_indices.push(index);
                }
                let cmd_resp = cmd
                    .execute(ctx, core_sol)
                    .map_err(|exec_err| SolHybridBatchError::from_exec(index, exec_err))?;
                cmd_resps.append(cmd_resp);
            }
            SolHybridStep::Tx(TxEnumCmd::Savepoint(..)) => {
                if savepoints >= SavepointCmd::NESTING_LIMIT {
                    return Err(SolHybridBatchError::TxExec(index, TxEnumError::SavepointLimit));
                }
                cmd_resps.append(CmdResp::NoData);
                let mut core_tx = core_sol.begin_tx();
                execute_cmds(ctx, &mut core_tx, cmds, cmd_resps, savepoints + 1)?;
                core_tx.rollback();
            }
            SolHybridStep::Tx(TxEnumCmd::Rollback(..)) => {
                if savepoints == 0 {
                    return Err(SolHybridBatchError::TxExec(index, TxEnumError::NoSavepoint));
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
        _ => Err(SolHybridBatchError::TxExec(first_index - 1, TxEnumError::NoRollback)),
    }
}

impl SolHybridBatchError {
    fn from_br_resolve(cmd_idx: usize, br_err: BrResolveError) -> Self {
        Self::BrResolve(cmd_idx, br_err)
    }
    fn from_exec(cmd_idx: usize, exec_err: SolHybridError) -> Self {
        match exec_err {
            SolHybridError::Ctl(ctl_err) => Self::CtlExec(cmd_idx, ctl_err),
            SolHybridError::Info(info_err) => Self::InfoExec(cmd_idx, info_err),
            SolHybridError::Stats(info_err) => Self::StatsExec(cmd_idx, info_err),
            SolHybridError::Val(val_err) => Self::ValExec(cmd_idx, val_err),
            SolHybridError::TryItems(val_err) => Self::TryItemsExec(cmd_idx, val_err),
        }
    }
}
