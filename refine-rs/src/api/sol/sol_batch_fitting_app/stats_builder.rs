use crate::{
    CmdResps, app::AppStatsCmd, ctl::err::SolChangeEnumError, err::BrResolveError, info::SolInfo, stats::SolStatsResp,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct StatsCmdBuilderInput<'a> {
    pub ctl: &'a CmdResps,
    /// Always empty for simple batch.
    pub ctl_fix: &'a CmdResps,
    /// Info which is generated after all the control/enforcement steps are done.
    pub info: &'a SolInfo,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) enum StatsCmdsError {
    CtlBrResolve(usize, usize, BrResolveError),
    CtlExec(usize, usize, SolChangeEnumError),
}

pub(super) fn execute_stats_cmds(
    core_sol: &mut rc::Sol,
    ctl_cmd_resps: &CmdResps,
    stats_cmds: Vec<AppStatsCmd>,
) -> Result<Vec<SolStatsResp>, StatsCmdsError> {
    let mut stats = Vec::with_capacity(stats_cmds.len());
    for (stats_index, AppStatsCmd { stats_cmd, ctl_cmds }) in stats_cmds.into_iter().enumerate() {
        // Avoid transactions when they are not necessary
        if ctl_cmds.is_empty() {
            stats.push(stats_cmd.execute(core_sol));
            continue;
        }
        let mut core_tx = core_sol.begin_tx();
        for (ctl_index, ctl_cmd) in ctl_cmds.into_iter().enumerate() {
            ctl_cmd
                .br_resolve(ctl_cmd_resps)
                .map_err(|br_err| StatsCmdsError::CtlBrResolve(stats_index, ctl_index, br_err))?
                .execute(&mut core_tx)
                .map_err(|exec_err| StatsCmdsError::CtlExec(stats_index, ctl_index, exec_err))?;
        }
        stats.push(stats_cmd.execute(&mut core_tx));
        core_tx.rollback();
    }
    Ok(stats)
}
