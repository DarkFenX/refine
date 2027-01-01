pub(crate) use merged_items::MergedItemsCache;
pub use shared::OptionExt;
#[cfg(feature = "dev")]
pub(crate) use stats::StatCapDeltaNosfsOptionsInt;
pub use stats::{
    StatAlignTime, StatAlignTimeError, StatCapDeltaNosfs, StatCapDeltaRegen, StatCapDeltaSrcKinds, StatCapSim,
    StatCapSimStagger, StatCritOptions, StatDmg, StatDmgApplied, StatDmgEntry, StatDmgEntryApplied,
    StatDmgEntryBreacher, StatDmgItemKinds, StatEhp, StatEhpLayer, StatErps, StatErpsLayer, StatErpsLayerRegen,
    StatFighterBay, StatHp, StatHpLayer, StatInJam, StatItemChargeOptions, StatJump, StatJumpConduit, StatJumpError,
    StatJumpPassenger, StatJumpPortal, StatJumpRange, StatJumpSelf, StatMaxWarpRangeError, StatMining, StatMiningEntry,
    StatMiningItemKinds, StatMiningResourceKind, StatNeutItemKinds, StatOutRepItemKinds, StatOutReps,
    StatProbingSizeError, StatResists, StatResistsLayer, StatResource, StatRounding, StatRps, StatRpsLayer,
    StatRpsLayerRegen, StatSensors, StatSensorsKind, StatSlotOrdered, StatSlotUnordered, StatTime, StatTimeError,
    StatTimeOptions, StatTimeOptionsBurst, StatTimeOptionsSim, StatWarpSpeedError,
};
pub(crate) use stats::{StatCapDeltaSrcKindsInt, StatCapSimStaggerInt};
pub use val::{
    ValActivationBlockedFail, ValCapitalModFail, ValCapitalModInfo, ValChargeGroupChargeInfo, ValChargeGroupFail,
    ValChargeSizeChargeInfo, ValChargeSizeFail, ValChargeVolumeChargeInfo, ValChargeVolumeFail, ValCloakingBlockedFail,
    ValDroneGroupFail, ValDroneGroupInfo, ValEffectCycleFail, ValEffectCycleItemInfo, ValEffectSecZoneEffectInfo,
    ValEffectSecZoneFail, ValEffectSecZoneItemInfo, ValEffectStopperFail, ValEffectStopperItemInfo, ValEnabled,
    ValFailItemIterator, ValFighterSquadSizeFail, ValFighterSquadSizeFighterInfo, ValItemKindFail, ValItemKindItemInfo,
    ValItemSecZoneFail, ValItemSecZoneItemInfo, ValItemVsShipKindFail, ValItemVsShipKindItemInfo, ValKind,
    ValMaxGroupFail, ValMaxGroupGroupInfo, ValMaxGroupItemInfo, ValMaxTypeFail, ValMaxTypeItemInfo, ValMaxTypeTypeInfo,
    ValModuleStateFail, ValModuleStateModuleInfo, ValNotLoadedItemFail, ValOptions, ValOptionsSol,
    ValOverloadSkillFail, ValOverloadSkillItemInfo, ValProjFilterFail, ValProjFilterItemInfo, ValProjImmunityFail,
    ValProjImmunityItemInfo, ValResourceFail, ValResourceItemInfo, ValResult, ValResultFit, ValResultSol,
    ValRigSizeFail, ValRigSizeItemInfo, ValShipKind, ValShipLimitFail, ValShipLimitItemInfo, ValShipStanceFail,
    ValSlotCountFail, ValSlotIndexFail, ValSlotIndexSlotInfo, ValSrqFail, ValSrqItemInfo, ValSrqSkillInfo,
    ValUnusableCapFail, ValUnusableCapItemInfo, ValUnusableResFail, ValUnusableResItemInfo, ValUnusableSlotFail,
};
pub(crate) use val::{
    ValOptionsInt, ValOptionsSolInt, ValResultFitFast, is_charge_group_mismatch, is_charge_size_mismatch,
    is_charge_volume_mismatch,
};
pub(in crate::svc) use vast::Vast;
use vast::VastFitData;

mod aggr;
mod maintain;
mod merged_items;
mod shared;
mod stats;
mod val;
mod vast;
