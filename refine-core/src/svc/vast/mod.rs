pub(crate) use merged_items::MergedItemsCache;
pub use shared::OptionExt;
#[cfg(feature = "dev")]
pub(crate) use stats::StatCapDeltaNosfsOptionsInt;
pub use stats::{
    StatAgilityError, StatCapDeltaNosfs, StatCapDeltaRegen, StatCapDeltaSrcKinds, StatCapSim, StatCapSimStagger,
    StatCritOptions, StatDmg, StatDmgApplied, StatDmgEntry, StatDmgEntryApplied, StatDmgEntryBreacher,
    StatDmgItemKinds, StatEhp, StatEhpLayer, StatErps, StatErpsLayer, StatErpsLayerRegen, StatFighterBay, StatHp,
    StatHpLayer, StatInJam, StatItemChargeOptions, StatJump, StatJumpConduit, StatJumpError, StatJumpPassenger,
    StatJumpPortal, StatJumpRange, StatJumpSelf, StatMaxWarpRangeError, StatMining, StatMiningEntry,
    StatMiningItemKinds, StatMiningResourceKind, StatNeutItemKinds, StatOutRepItemKinds, StatOutReps,
    StatProbingSizeError, StatResists, StatResistsLayer, StatResource, StatRps, StatRpsLayer, StatRpsLayerRegen,
    StatSensors, StatSensorsKind, StatSlotOrdered, StatSlotUnordered, StatTime, StatTimeError, StatTimeOptions,
    StatTimeOptionsBurst, StatTimeOptionsSim, StatWarpSpeedError,
};
pub(crate) use stats::{StatCapDeltaSrcKindsInt, StatCapSimStaggerInt};
pub use val::{
    ValActivationBlockedIssue, ValCapitalModInfo, ValCapitalModIssue, ValChargeGroupChargeInfo, ValChargeGroupIssue,
    ValChargeSizeChargeInfo, ValChargeSizeIssue, ValChargeVolumeChargeInfo, ValChargeVolumeIssue,
    ValCloakingBlockedIssue, ValDroneGroupInfo, ValDroneGroupIssue, ValEffectSecZoneEffectInfo, ValEffectSecZoneIssue,
    ValEffectSecZoneItemInfo, ValEffectStopperIssue, ValEffectStopperItemInfo, ValEnabled,
    ValFighterSquadSizeFighterInfo, ValFighterSquadSizeIssue, ValIssueItemIterator, ValItemKindIssue,
    ValItemKindItemInfo, ValItemSecZoneIssue, ValItemSecZoneItemInfo, ValItemVsShipKindIssue,
    ValItemVsShipKindItemInfo, ValKind, ValMaxGroupGroupInfo, ValMaxGroupIssue, ValMaxGroupItemInfo, ValMaxTypeIssue,
    ValMaxTypeItemInfo, ValMaxTypeTypeInfo, ValModuleStateIssue, ValModuleStateModuleInfo, ValNotLoadedItemIssue,
    ValOptions, ValOptionsSol, ValOverloadSkillIssue, ValOverloadSkillItemInfo, ValProjFilterIssue,
    ValProjFilterItemInfo, ValProjImmunityIssue, ValProjImmunityItemInfo, ValResourceIssue, ValResourceItemInfo,
    ValResult, ValResultFit, ValResultSol, ValRigSizeIssue, ValRigSizeItemInfo, ValShipKind, ValShipLimitIssue,
    ValShipLimitItemInfo, ValShipStanceIssue, ValSlotCountIssue, ValSlotIndexIssue, ValSlotIndexSlotInfo, ValSrqIssue,
    ValSrqItemInfo, ValSrqSkillInfo, ValUnusableCapIssue, ValUnusableCapItemInfo, ValUnusableResIssue,
    ValUnusableResItemInfo, ValUnusableSlotIssue,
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
