use crate::{ctl::SolChangeEnumCmdBr, stats::SolStatsCmd};

/// Stats command of a fitting app batch, with control commands which are applied for it only.
pub struct AppStatsCmd {
    pub(super) stats_cmd: SolStatsCmd,
    pub(super) ctl_cmds: Vec<SolChangeEnumCmdBr>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl AppStatsCmd {
    pub const fn new(stats_cmd: SolStatsCmd) -> Self {
        Self {
            stats_cmd,
            ctl_cmds: Vec::new(),
        }
    }
    pub fn with_ctl_cmds(mut self, ctl_cmds: impl IntoIterator<Item = SolChangeEnumCmdBr>) -> Self {
        self.ctl_cmds.extend(ctl_cmds);
        self
    }
}
