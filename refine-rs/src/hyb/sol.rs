use crate::{
    CmdResp, CmdResps, FitIdBr, FleetIdBr, ItemIdBr,
    ctl::{
        AutochargeChangeCmd, BoosterAddCmd, BoosterChangeCmd, CharacterChangeCmd, CharacterSetCmd, CharacterUnsetCmd,
        ChargeChangeCmd, DroneAddCmdBr, DroneChangeCmdBr, FighterAddCmdBr, FighterChangeCmdBr, FitAddCmdBr,
        FitChangeCmdBr, FitRemoveCmd, FleetAddCmdBr, FleetChangeCmdBr, FleetRemoveCmd, FwEffectAddCmd,
        FwEffectChangeCmd, ImplantAddCmd, ImplantChangeCmd, ItemAutodetectAddCmd, ItemRemoveCmd, ModuleAddCmdBr,
        ModuleChangeCmdBr, ProjEffectAddCmdBr, ProjEffectChangeCmdBr, RigAddCmd, RigChangeCmd, ServiceAddCmd,
        ServiceChangeCmd, ShipChangeCmd, ShipSetCmd, ShipUnsetCmd, SkillAddCmd, SkillChangeCmd, SolChangeCmd,
        SolChangeEnumCmd, SolChangeEnumCmdBr, StanceChangeCmd, StanceSetCmd, StanceUnsetCmd, SubsystemAddCmd,
        SubsystemChangeCmd, SwEffectAddCmd, SwEffectChangeCmd, err::SolChangeEnumError,
    },
    err::BrResolveError,
    info::{
        FitInfoCmdBr, FleetInfoCmdBr, ItemInfoCmdBr, SolInfoCmdBr, SolInfoEnumCmd, SolInfoEnumCmdBr,
        err::SolInfoEnumError,
    },
    stats::{
        FitStatsCmdBr, FleetStatsCmdBr, ItemStatsCmdBr, SolStatsCmdBr, SolStatsEnumCmd, SolStatsEnumCmdBr,
        err::SolStatsEnumError,
    },
    svc::SolCtx,
    trial::{FitTryItemsCmdBr, SolTryItemsEnumCmd, SolTryItemsEnumCmdBr, err::SolTryItemsEnumError},
    tx::{RollbackCmd, SavepointCmd, TxEnumCmd},
    val::{FitValCmdBr, SolValCmdBr, SolValEnumCmd, SolValEnumCmdBr, err::SolValEnumError},
};

#[derive(Clone)]
pub(crate) enum SolHybridCmd {
    Ctl(SolChangeEnumCmd),
    Info(SolInfoEnumCmd),
    Stats(SolStatsEnumCmd),
    Val(SolValEnumCmd),
    TryItems(SolTryItemsEnumCmd),
}

/// Single (non-backref) commands should not carry transaction-related variants, they are spared
/// from that using this type.
pub(crate) enum SolHybridStep {
    Tx(TxEnumCmd),
    Cmd(SolHybridCmd),
}

#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(untagged))]
#[derive(Clone)]
pub enum SolHybridCmdBr {
    Tx(TxEnumCmd),
    Ctl(SolChangeEnumCmdBr),
    Info(SolInfoEnumCmdBr),
    Stats(SolStatsEnumCmdBr),
    Val(SolValEnumCmdBr),
    TryItems(SolTryItemsEnumCmdBr),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
// Transactions
impl SavepointCmd {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Tx(self.into_tx())
    }
}
impl RollbackCmd {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Tx(self.into_tx())
    }
}
// Solar system
impl SolChangeCmd {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br())
    }
}
// Fleet
impl FleetAddCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br())
    }
}
impl FleetChangeCmdBr {
    pub const fn into_sol_hyb_br(self, fleet_id: impl [const] Into<FleetIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fleet_id))
    }
}
impl FleetRemoveCmd {
    pub const fn into_sol_hyb_br(self, fleet_id: impl [const] Into<FleetIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fleet_id))
    }
}
// Fit
impl FitAddCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br())
    }
}
impl FitChangeCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl FitRemoveCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
// Item
impl ItemAutodetectAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl ItemRemoveCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - autocharge
impl AutochargeChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - booster
impl BoosterAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl BoosterChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - character
impl CharacterSetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl CharacterChangeCmd {
    pub const fn into_sol_hyb_br_via_fit(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_fit(fit_id))
    }
    pub const fn into_sol_hyb_br_via_item(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_item(item_id))
    }
}
impl CharacterUnsetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
// Item - charge
impl ChargeChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - drone
impl DroneAddCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl DroneChangeCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - fighter
impl FighterAddCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl FighterChangeCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - fit-wide effect
impl FwEffectAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl FwEffectChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - implant
impl ImplantAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl ImplantChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - module
impl ModuleAddCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl ModuleChangeCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - projected effect
impl ProjEffectAddCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br())
    }
}
impl ProjEffectChangeCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - rig
impl RigAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl RigChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - service
impl ServiceAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl ServiceChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - ship
impl ShipSetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl ShipChangeCmd {
    pub const fn into_sol_hyb_br_via_fit(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_fit(fit_id))
    }
    pub const fn into_sol_hyb_br_via_item(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_item(item_id))
    }
}
impl ShipUnsetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
// Item - skill
impl SkillAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl SkillChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - stance
impl StanceSetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl StanceChangeCmd {
    pub const fn into_sol_hyb_br_via_fit(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_fit(fit_id))
    }
    pub const fn into_sol_hyb_br_via_item(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br_via_item(item_id))
    }
}
impl StanceUnsetCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
// Item - subsystem
impl SubsystemAddCmd {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(fit_id))
    }
}
impl SubsystemChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Item - system-wide effect
impl SwEffectAddCmd {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br())
    }
}
impl SwEffectChangeCmd {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Ctl(self.into_sol_ctl_br(item_id))
    }
}
// Info
impl SolInfoCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Info(self.into_sol_info_br())
    }
}
impl FleetInfoCmdBr {
    pub const fn into_sol_hyb_br(self, fleet_id: impl [const] Into<FleetIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Info(self.into_sol_info_br(fleet_id))
    }
}
impl FitInfoCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Info(self.into_sol_info_br(fit_id))
    }
}
impl ItemInfoCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Info(self.into_sol_info_br(item_id))
    }
}
// Stats
impl SolStatsCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Stats(self.into_sol_stats_br())
    }
}
impl FleetStatsCmdBr {
    pub const fn into_sol_hyb_br(self, fleet_id: impl [const] Into<FleetIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Stats(self.into_sol_stats_br(fleet_id))
    }
}
impl FitStatsCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Stats(self.into_sol_stats_br(fit_id))
    }
}
impl ItemStatsCmdBr {
    pub const fn into_sol_hyb_br(self, item_id: impl [const] Into<ItemIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Stats(self.into_sol_stats_br(item_id))
    }
}
// Validation
impl SolValCmdBr {
    pub const fn into_sol_hyb_br(self) -> SolHybridCmdBr {
        SolHybridCmdBr::Val(self.into_sol_val_br())
    }
}
impl FitValCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::Val(self.into_sol_val_br(fit_id))
    }
}
// Try items
impl FitTryItemsCmdBr {
    pub const fn into_sol_hyb_br(self, fit_id: impl [const] Into<FitIdBr>) -> SolHybridCmdBr {
        SolHybridCmdBr::TryItems(self.into_sol_try_br(fit_id))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolHybridCmdBr {
    pub(crate) fn br_resolve(self, resps: &CmdResps) -> Result<SolHybridStep, BrResolveError> {
        Ok(SolHybridStep::Cmd(match self {
            Self::Tx(tx_cmd) => return Ok(SolHybridStep::Tx(tx_cmd)),
            Self::Ctl(ctl_cmd) => SolHybridCmd::Ctl(ctl_cmd.br_resolve(resps)?),
            Self::Info(info_cmd) => SolHybridCmd::Info(info_cmd.br_resolve(resps)?),
            Self::Stats(stats_cmd) => SolHybridCmd::Stats(stats_cmd.br_resolve(resps)?),
            Self::Val(val_cmd) => SolHybridCmd::Val(val_cmd.br_resolve(resps)?),
            Self::TryItems(try_cmd) => SolHybridCmd::TryItems(try_cmd.br_resolve(resps)?),
        }))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolHybridCmd {
    pub(crate) fn execute(self, ctx: SolCtx, core_sol: &mut rc::Sol) -> Result<CmdResp, SolHybridError> {
        Ok(match self {
            Self::Ctl(ctl_cmd) => ctl_cmd.execute(core_sol)?,
            Self::Info(info_cmd) => info_cmd.execute(ctx, core_sol)?,
            Self::Stats(stats_cmd) => stats_cmd.execute(core_sol)?,
            Self::Val(val_cmd) => val_cmd.execute(core_sol)?,
            Self::TryItems(try_cmd) => try_cmd.execute(core_sol)?,
        })
    }
}

#[derive(thiserror::Error, Debug)]
pub enum SolHybridError {
    #[error(transparent)]
    Ctl(#[from] SolChangeEnumError),
    #[error(transparent)]
    Info(#[from] SolInfoEnumError),
    #[error(transparent)]
    Stats(#[from] SolStatsEnumError),
    #[error(transparent)]
    Val(#[from] SolValEnumError),
    #[error(transparent)]
    TryItems(#[from] SolTryItemsEnumError),
}
