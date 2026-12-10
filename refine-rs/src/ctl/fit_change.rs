use crate::{
    CmdResp, CmdResps, ItemId, ItemIdBr,
    ctl::{
        AutochargeChangeCmd, BoosterAddCmd, BoosterChangeCmd, CharacterChangeCmd, CharacterSetCmd, CharacterUnsetCmd,
        ChargeChangeCmd, DroneAddCmd, DroneAddCmdBr, DroneAddCmdGen, DroneChangeCmd, DroneChangeCmdBr, FighterAddCmd,
        FighterAddCmdBr, FighterAddCmdGen, FighterChangeCmd, FighterChangeCmdBr, FitChangeCmd, FwEffectAddCmd,
        FwEffectChangeCmd, ImplantAddCmd, ImplantChangeCmd, ItemAutodetectAddCmd, ItemRemoveCmd, ModuleAddCmd,
        ModuleAddCmdBr, ModuleAddCmdGen, ModuleChangeCmd, ModuleChangeCmdBr, RigAddCmd, RigChangeCmd, ServiceAddCmd,
        ServiceChangeCmd, ShipChangeCmd, ShipSetCmd, ShipUnsetCmd, SkillAddCmd, SkillChangeCmd, StanceChangeCmd,
        StanceSetCmd, StanceUnsetCmd, SubsystemAddCmd, SubsystemChangeCmd,
        core::{
            AutochargeChangeCmdCtxItemGen, BoosterChangeCmdCtxItemGen, ChargeChangeCmdCtxItemGen,
            DroneChangeCmdCtxItemGen, FighterChangeCmdCtxItemGen, FwEffectChangeCmdCtxItemGen,
            ImplantChangeCmdCtxItemGen, ItemRemoveCmdCtxItemGen, ModuleChangeCmdCtxItemGen, RigChangeCmdCtxItemGen,
            ServiceChangeCmdCtxItemGen, SkillChangeCmdCtxItemGen, SubsystemChangeCmdCtxItemGen,
        },
        err::{
            DroneAddError, FighterAddError, FitChangeError, FitCharacterChangeError, FitItemGetAutochargeChangeError,
            FitItemGetBoosterChangeError, FitItemGetChargeChangeError, FitItemGetDroneChangeError,
            FitItemGetFighterChangeError, FitItemGetFwEffectChangeError, FitItemGetImplantChangeError,
            FitItemGetItemRemoveError, FitItemGetModuleChangeError, FitItemGetRigChangeError,
            FitItemGetServiceChangeError, FitItemGetSkillChangeError, FitItemGetSubsystemChangeError,
            FitShipChangeError, FitStanceChangeError, ItemAutodetectAddError, ModuleAddError, RigAddError,
            ServiceAddError, SkillAddError,
        },
    },
    err::BrResolveError,
};

pub type FitChangeEnumCmd = FitChangeEnumCmdGen<ItemId>;
pub type FitChangeEnumCmdBr = FitChangeEnumCmdGen<ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "type", rename_all = "snake_case"),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub enum FitChangeEnumCmdGen<I> {
    // Fit
    FitChange(FitChangeCmd),
    // Item
    ItemAutodetectAdd(ItemAutodetectAddCmd),
    ItemRemove(ItemRemoveCmdCtxItemGen<I>),
    // Item - autocharge
    AutochargeChange(AutochargeChangeCmdCtxItemGen<I>),
    // Item - booster
    BoosterAdd(BoosterAddCmd),
    BoosterChange(BoosterChangeCmdCtxItemGen<I>),
    // Item - character
    CharacterSet(CharacterSetCmd),
    CharacterChange(CharacterChangeCmd),
    CharacterUnset(CharacterUnsetCmd),
    // Item - charge
    ChargeChange(ChargeChangeCmdCtxItemGen<I>),
    // Item - drone
    DroneAdd(DroneAddCmdGen<I>),
    DroneChange(DroneChangeCmdCtxItemGen<I>),
    // Item - fighter
    FighterAdd(FighterAddCmdGen<I>),
    FighterChange(FighterChangeCmdCtxItemGen<I>),
    // Item - fit-wide effect
    FwEffectAdd(FwEffectAddCmd),
    FwEffectChange(FwEffectChangeCmdCtxItemGen<I>),
    // Item - implant
    ImplantAdd(ImplantAddCmd),
    ImplantChange(ImplantChangeCmdCtxItemGen<I>),
    // Item - module
    ModuleAdd(ModuleAddCmdGen<I>),
    ModuleChange(ModuleChangeCmdCtxItemGen<I>),
    // Item - rig
    RigAdd(RigAddCmd),
    RigChange(RigChangeCmdCtxItemGen<I>),
    // Item - service
    ServiceAdd(ServiceAddCmd),
    ServiceChange(ServiceChangeCmdCtxItemGen<I>),
    // Item - ship
    ShipSet(ShipSetCmd),
    ShipChange(ShipChangeCmd),
    ShipUnset(ShipUnsetCmd),
    // Item - skill
    SkillAdd(SkillAddCmd),
    SkillChange(SkillChangeCmdCtxItemGen<I>),
    // Item - stance
    StanceSet(StanceSetCmd),
    StanceChange(StanceChangeCmd),
    StanceUnset(StanceUnsetCmd),
    // Item - subsystem
    SubsystemAdd(SubsystemAddCmd),
    SubsystemChange(SubsystemChangeCmdCtxItemGen<I>),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
// Fit
impl FitChangeCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::FitChange(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::FitChange(self)
    }
}
// Item
impl ItemRemoveCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ItemRemove(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ItemRemove(self.into_ctx_item_br(item_id))
    }
}
// Item - autocharge
impl AutochargeChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::AutochargeChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::AutochargeChange(self.into_ctx_item_br(item_id))
    }
}
// Item - booster
impl BoosterAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::BoosterAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::BoosterAdd(self)
    }
}
impl BoosterChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::BoosterChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::BoosterChange(self.into_ctx_item_br(item_id))
    }
}
// Item - character
impl CharacterSetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::CharacterSet(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::CharacterSet(self)
    }
}
impl CharacterChangeCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::CharacterChange(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::CharacterChange(self)
    }
}
impl CharacterUnsetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::CharacterUnset(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::CharacterUnset(self)
    }
}
// Item - charge
impl ChargeChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ChargeChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ChargeChange(self.into_ctx_item_br(item_id))
    }
}
// Item - drone
impl DroneAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::DroneAdd(self)
    }
}
impl DroneAddCmdBr {
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::DroneAdd(self)
    }
}
impl DroneChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::DroneChange(self.into_ctx_item(item_id))
    }
}
impl DroneChangeCmdBr {
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::DroneChange(self.into_ctx_item_br(item_id))
    }
}
// Item - fighter
impl FighterAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::FighterAdd(self)
    }
}
impl FighterAddCmdBr {
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::FighterAdd(self)
    }
}
impl FighterChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::FighterChange(self.into_ctx_item(item_id))
    }
}
impl FighterChangeCmdBr {
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::FighterChange(self.into_ctx_item_br(item_id))
    }
}
// Item - fit-wide effect
impl FwEffectAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::FwEffectAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::FwEffectAdd(self)
    }
}
impl FwEffectChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::FwEffectChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::FwEffectChange(self.into_ctx_item_br(item_id))
    }
}
// Item - implant
impl ImplantAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ImplantAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ImplantAdd(self)
    }
}
impl ImplantChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ImplantChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ImplantChange(self.into_ctx_item_br(item_id))
    }
}
// Item - module
impl ModuleAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ModuleAdd(self)
    }
}
impl ModuleAddCmdBr {
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ModuleAdd(self)
    }
}
impl ModuleChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ModuleChange(self.into_ctx_item(item_id))
    }
}
impl ModuleChangeCmdBr {
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ModuleChange(self.into_ctx_item_br(item_id))
    }
}
// Item
impl ItemAutodetectAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ItemAutodetectAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ItemAutodetectAdd(self)
    }
}
// Item - rig
impl RigAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::RigAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::RigAdd(self)
    }
}
impl RigChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::RigChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::RigChange(self.into_ctx_item_br(item_id))
    }
}
// Item - service
impl ServiceAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ServiceAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ServiceAdd(self)
    }
}
impl ServiceChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ServiceChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ServiceChange(self.into_ctx_item_br(item_id))
    }
}
// Item - ship
impl ShipSetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ShipSet(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ShipSet(self)
    }
}
impl ShipChangeCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ShipChange(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ShipChange(self)
    }
}
impl ShipUnsetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::ShipUnset(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::ShipUnset(self)
    }
}
// Item - skill
impl SkillAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::SkillAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::SkillAdd(self)
    }
}
impl SkillChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::SkillChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::SkillChange(self.into_ctx_item_br(item_id))
    }
}
// Item - stance
impl StanceSetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::StanceSet(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::StanceSet(self)
    }
}
impl StanceChangeCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::StanceChange(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::StanceChange(self)
    }
}
impl StanceUnsetCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::StanceUnset(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::StanceUnset(self)
    }
}
// Item - subsystem
impl SubsystemAddCmd {
    pub const fn into_fit_ctl(self) -> FitChangeEnumCmd {
        FitChangeEnumCmd::SubsystemAdd(self)
    }
    pub const fn into_fit_ctl_br(self) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::SubsystemAdd(self)
    }
}
impl SubsystemChangeCmd {
    pub const fn into_fit_ctl(self, item_id: ItemId) -> FitChangeEnumCmd {
        FitChangeEnumCmd::SubsystemChange(self.into_ctx_item(item_id))
    }
    pub const fn into_fit_ctl_br(self, item_id: impl [const] Into<ItemIdBr>) -> FitChangeEnumCmdBr {
        FitChangeEnumCmdBr::SubsystemChange(self.into_ctx_item_br(item_id))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitChangeEnumCmdBr {
    pub(crate) fn br_resolve(self, resps: &CmdResps) -> Result<FitChangeEnumCmd, BrResolveError> {
        Ok(match self {
            // Fit
            Self::FitChange(cmd) => FitChangeEnumCmd::FitChange(cmd),
            // Item
            Self::ItemAutodetectAdd(cmd) => FitChangeEnumCmd::ItemAutodetectAdd(cmd),
            Self::ItemRemove(cmd) => FitChangeEnumCmd::ItemRemove(cmd.br_resolve(resps)?),
            // Item - autocharge
            Self::AutochargeChange(cmd) => FitChangeEnumCmd::AutochargeChange(cmd.br_resolve(resps)?),
            // Item - booster
            Self::BoosterAdd(cmd) => FitChangeEnumCmd::BoosterAdd(cmd),
            Self::BoosterChange(cmd) => FitChangeEnumCmd::BoosterChange(cmd.br_resolve(resps)?),
            // Item - character
            Self::CharacterSet(cmd) => FitChangeEnumCmd::CharacterSet(cmd),
            Self::CharacterChange(cmd) => FitChangeEnumCmd::CharacterChange(cmd),
            Self::CharacterUnset(cmd) => FitChangeEnumCmd::CharacterUnset(cmd),
            // Item - charge
            Self::ChargeChange(cmd) => FitChangeEnumCmd::ChargeChange(cmd.br_resolve(resps)?),
            // Item - drone
            Self::DroneAdd(cmd) => FitChangeEnumCmd::DroneAdd(cmd.br_resolve(resps)?),
            Self::DroneChange(cmd) => FitChangeEnumCmd::DroneChange(cmd.br_resolve(resps)?),
            // Item - fighter
            Self::FighterAdd(cmd) => FitChangeEnumCmd::FighterAdd(cmd.br_resolve(resps)?),
            Self::FighterChange(cmd) => FitChangeEnumCmd::FighterChange(cmd.br_resolve(resps)?),
            // Item - fit-wide effect
            Self::FwEffectAdd(cmd) => FitChangeEnumCmd::FwEffectAdd(cmd),
            Self::FwEffectChange(cmd) => FitChangeEnumCmd::FwEffectChange(cmd.br_resolve(resps)?),
            // Item - implant
            Self::ImplantAdd(cmd) => FitChangeEnumCmd::ImplantAdd(cmd),
            Self::ImplantChange(cmd) => FitChangeEnumCmd::ImplantChange(cmd.br_resolve(resps)?),
            // Item - drone
            Self::ModuleAdd(cmd) => FitChangeEnumCmd::ModuleAdd(cmd.br_resolve(resps)?),
            Self::ModuleChange(cmd) => FitChangeEnumCmd::ModuleChange(cmd.br_resolve(resps)?),
            // Item - rig
            Self::RigAdd(cmd) => FitChangeEnumCmd::RigAdd(cmd),
            Self::RigChange(cmd) => FitChangeEnumCmd::RigChange(cmd.br_resolve(resps)?),
            // Item - service
            Self::ServiceAdd(cmd) => FitChangeEnumCmd::ServiceAdd(cmd),
            Self::ServiceChange(cmd) => FitChangeEnumCmd::ServiceChange(cmd.br_resolve(resps)?),
            // Item - ship
            Self::ShipSet(cmd) => FitChangeEnumCmd::ShipSet(cmd),
            Self::ShipChange(cmd) => FitChangeEnumCmd::ShipChange(cmd),
            Self::ShipUnset(cmd) => FitChangeEnumCmd::ShipUnset(cmd),
            // Item - skill
            Self::SkillAdd(cmd) => FitChangeEnumCmd::SkillAdd(cmd),
            Self::SkillChange(cmd) => FitChangeEnumCmd::SkillChange(cmd.br_resolve(resps)?),
            // Item - stance
            Self::StanceSet(cmd) => FitChangeEnumCmd::StanceSet(cmd),
            Self::StanceChange(cmd) => FitChangeEnumCmd::StanceChange(cmd),
            Self::StanceUnset(cmd) => FitChangeEnumCmd::StanceUnset(cmd),
            // Item - subsystem
            Self::SubsystemAdd(cmd) => FitChangeEnumCmd::SubsystemAdd(cmd),
            Self::SubsystemChange(cmd) => FitChangeEnumCmd::SubsystemChange(cmd.br_resolve(resps)?),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitChangeEnumCmd {
    pub(crate) fn execute(self, core_fit: &mut rc::Fit) -> Result<CmdResp, FitChangeEnumError> {
        Ok(match self {
            // Fit
            Self::FitChange(cmd) => cmd.execute(core_fit)?.into(),
            // Item
            Self::ItemAutodetectAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::ItemRemove(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - autocharge
            Self::AutochargeChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - booster
            Self::BoosterAdd(cmd) => cmd.execute(core_fit).into(),
            Self::BoosterChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - character
            Self::CharacterSet(cmd) => cmd.execute(core_fit).into(),
            Self::CharacterChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            #[expect(clippy::unit_arg)]
            Self::CharacterUnset(cmd) => cmd.execute(core_fit).into(),
            // Item - charge
            Self::ChargeChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - drone
            Self::DroneAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::DroneChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - fighter
            Self::FighterAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::FighterChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - fit-wide effect
            Self::FwEffectAdd(cmd) => cmd.execute(core_fit).into(),
            Self::FwEffectChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - implant
            Self::ImplantAdd(cmd) => cmd.execute(core_fit).into(),
            Self::ImplantChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - module
            Self::ModuleAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::ModuleChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - rig
            Self::RigAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::RigChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - service
            Self::ServiceAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::ServiceChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - ship
            Self::ShipSet(cmd) => cmd.execute(core_fit).into(),
            Self::ShipChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            #[expect(clippy::unit_arg)]
            Self::ShipUnset(cmd) => cmd.execute(core_fit).into(),
            // Item - skill
            Self::SkillAdd(cmd) => cmd.execute(core_fit)?.into(),
            Self::SkillChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            // Item - stance
            Self::StanceSet(cmd) => cmd.execute(core_fit).into(),
            Self::StanceChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
            #[expect(clippy::unit_arg)]
            Self::StanceUnset(cmd) => cmd.execute(core_fit).into(),
            // Item - subsystem
            Self::SubsystemAdd(cmd) => cmd.execute(core_fit).into(),
            Self::SubsystemChange(cmd) => cmd.execute_via_fit(core_fit)?.into(),
        })
    }
}

#[derive(thiserror::Error, Debug)]
pub enum FitChangeEnumError {
    // Fit
    #[error("failed to change fit")]
    FitChange(#[from] FitChangeError),
    // Item
    #[error("failed to add autodetected item")]
    ItemAutodetectAdd(#[from] ItemAutodetectAddError),
    #[error("failed to remove item")]
    ItemRemove(#[from] FitItemGetItemRemoveError),
    // Item - autocharge
    #[error("failed to change autocharge")]
    AutochargeChange(#[from] FitItemGetAutochargeChangeError),
    // Item - booster
    #[error("failed to change booster")]
    BoosterChange(#[from] FitItemGetBoosterChangeError),
    // Item - character
    #[error("failed to change character")]
    CharacterChange(#[from] FitCharacterChangeError),
    // Item - charge
    #[error("failed to change charge")]
    ChargeChange(#[from] FitItemGetChargeChangeError),
    // Item - drone
    #[error("failed to add drone")]
    DroneAdd(#[from] DroneAddError),
    #[error("failed to change drone")]
    DroneChange(#[from] FitItemGetDroneChangeError),
    // Item - fighter
    #[error("failed to add fighter")]
    FighterAdd(#[from] FighterAddError),
    #[error("failed to change fighter")]
    FighterChange(#[from] FitItemGetFighterChangeError),
    // Item - fit-wide effect
    #[error("failed to change fit-wide effect")]
    FwEffectChange(#[from] FitItemGetFwEffectChangeError),
    // Item - implant
    #[error("failed to change implant")]
    ImplantChange(#[from] FitItemGetImplantChangeError),
    // Item - module
    #[error("failed to add module")]
    ModuleAdd(#[from] ModuleAddError),
    #[error("failed to change module")]
    ModuleChange(#[from] FitItemGetModuleChangeError),
    // Item - rig
    #[error("failed to add rig")]
    RigAdd(#[from] RigAddError),
    #[error("failed to change rig")]
    RigChange(#[from] FitItemGetRigChangeError),
    // Item - service
    #[error("failed to add service")]
    ServiceAdd(#[from] ServiceAddError),
    #[error("failed to change service")]
    ServiceChange(#[from] FitItemGetServiceChangeError),
    // Item - ship
    #[error("failed to change ship")]
    ShipChange(#[from] FitShipChangeError),
    // Item - skill
    #[error("failed to add skill")]
    SkillAdd(#[from] SkillAddError),
    #[error("failed to change skill")]
    SkillChange(#[from] FitItemGetSkillChangeError),
    // Item - stance
    #[error("failed to change stance")]
    StanceChange(#[from] FitStanceChangeError),
    // Item - subsystem
    #[error("failed to change subsystem")]
    SubsystemChange(#[from] FitItemGetSubsystemChangeError),
}
