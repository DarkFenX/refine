//! Stats-related exports
pub use crate::{
    api::{FitStats, FleetStats, ItemStats, ItemStatsCommon, SolStats, StatCtlAffectors, SwitchedItemStats},
    svc::vast::{
        StatCapDeltaNosfs, StatCapDeltaRegen, StatCapDeltaSrcKinds, StatCapSim, StatCapSimStagger, StatCritOptions,
        StatDmg, StatDmgApplied, StatDmgEntry, StatDmgEntryApplied, StatDmgEntryBreacher, StatDmgItemKinds, StatEhp,
        StatEhpLayer, StatErps, StatErpsLayer, StatErpsLayerRegen, StatFighterBay, StatHp, StatHpLayer, StatInJam,
        StatItemChargeOptions, StatJump, StatJumpConduit, StatJumpPassenger, StatJumpPortal, StatJumpRange,
        StatJumpSelf, StatMining, StatMiningEntry, StatMiningItemKinds, StatMiningResourceKind, StatNeutItemKinds,
        StatOutRepItemKinds, StatOutReps, StatResists, StatResistsLayer, StatResource, StatRounding, StatRps,
        StatRpsLayer, StatRpsLayerRegen, StatSensors, StatSensorsKind, StatSlotOrdered, StatSlotUnordered, StatTime,
        StatTimeOptions, StatTimeOptionsBurst, StatTimeOptionsSim,
    },
};

pub mod err {
    pub use crate::{
        api::{
            StatFitAppliedError, StatFitCharacterError, StatFitShipAppliedError, StatFitShipError,
            StatFleetAppliedError, StatItemAppliedError, StatItemError,
        },
        svc::vast::{
            StatAgilityError, StatJumpError, StatMaxWarpRangeError, StatProbingSizeError, StatTimeError,
            StatWarpSpeedError,
        },
    };
}
