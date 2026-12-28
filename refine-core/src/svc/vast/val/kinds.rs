/// Validation a fit or a solar system can be checked with.
///
/// The snake case form of a variant name is its key in serialized validation options.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum ValKind {
    // Generic
    /// Fails for any items which are not loaded. Items can become not loaded when they were added
    /// to a fit, but current data source does not have an EVE item with corresponding type ID.
    NotLoadedItem,
    /// Any EVE item usually can be represented by a single item kind in the lib. For example, an
    /// item from Implant category with "boosterness" attribute is a booster. This validation checks
    /// relations between user-defined item kind and item kind detected for a backing EVE item.
    ItemKind,
    /// Fails when a direct skill requirement is not satisfied for an item.
    SkillReqs,
    /// Fails when an item has running effects which need charges to cycle, and there are not enough
    /// of them for a cycle (e.g. launcher without missiles).
    EffectCharges,
    /// Fails when an item has running effects which should cycle, but cycle time of those effect is
    /// not valid (e.g. 0 or negative).
    EffectDuration,
    // Implants/boosters
    /// Fails when multiple implants attempt to take the same slot.
    ImplantSlotIndex,
    /// Fails when multiple boosters attempt to take the same slot.
    BoosterSlotIndex,
    // Shared between mod-alike items
    /// Fails when items take more CPU than ship can produce.
    ///
    /// EVE rounds use and output of every item, and halves (e.g. 10.395) can go either way. This
    /// validation rounds all of them in favor of a fit: use is rounded down, output is rounded up.
    CpuOptimistic,
    /// Fails when items can take more CPU than ship can produce, depending on rounding.
    ///
    /// Unlike the optimistic validation, this one rounds all the halves against a fit.
    CpuPessimistic,
    /// Fails when items take more PG than ship can produce.
    ///
    /// EVE rounds use and output of every item, and halves (e.g. 10.395) can go either way. This
    /// validation rounds all of them in favor of a fit: use is rounded down, output is rounded up.
    PowergridOptimistic,
    /// Fails when items can take more PG than ship can produce, depending on rounding.
    ///
    /// Unlike the optimistic validation, this one rounds all the halves against a fit.
    PowergridPessimistic,
    /// When a fit has any items which can be fit to specific set of ships (identified by ship list
    /// and ship group list), and ship does not fall into it, this validation is failed for those
    /// items.
    ShipLimit,
    /// When an item has limit on how many items from its group can be fitted, and count of fitted
    /// items exceeds that, this validation fails. Limit of 0 means no limit.
    MaxGroupFitted,
    /// When an item has limit on how many items from its group can be online, and count of online
    /// items exceeds that, this validation fails. Limit of 0 means no limit.
    MaxGroupOnline,
    /// When an item has limit on how many items from its group can be active, and count of active
    /// items exceeds that, this validation fails. Limit of 0 means no limit.
    MaxGroupActive,
    /// When an item has limit on how many items with the same type ID can be fitted, and count of
    /// fitted items exceeds that, this validation fails. Limit of 0 means no limit.
    MaxTypeFitted,
    /// Checks that structure items are not fit to a ship fit, and ship items are not fit to a
    /// structure fit. Type of fit is defined by its ship kind.
    ItemVsShipKind,
    // Modules
    /// If any of high slot modules occupy slots with indices higher than ship supports, this
    /// validation fails, only for those modules.
    HighSlotCount,
    /// If any of medium slot modules occupy slots with indices higher than ship supports, this
    /// validation fails, only for those modules.
    MidSlotCount,
    /// If any of low slot modules occupy slots with indices higher than ship supports, this
    /// validation fails, only for those modules.
    LowSlotCount,
    /// If count of taken turret slots is higher than ship provides, this validation fails for all
    /// modules which need a turret slot.
    TurretSlotCount,
    /// If count of taken launcher slots is higher than ship provides, this validation fails for all
    /// modules which need a launcher slot.
    LauncherSlotCount,
    /// If any module has state higher than it supports (e.g. active bulkhead), this validation
    /// fails.
    ModuleState,
    /// Fails when any capital modules (large-volume modules) are fit to subcapital ships.
    CapitalModule,
    /// Fails when fit has any items overloaded, and overload skill requirement is not satisfied.
    OverloadSkill,
    /// Fails when any item consumes more cap than ship has. Only on-fit items which consume cap are
    /// considered for this, anything else (e.g. incoming neutralizers) are ignored.
    UnusableCap,
    // Charges
    /// Some modules restrict charges which can be loaded into them by group; if charge from
    /// disallowed group is loaded, validation fails for charge.
    ChargeGroup,
    /// Some charges and modules have charge size set. When a module specifies it, and has a charge
    /// without size or with mismatching size loaded, this validation fails for the charge.
    ChargeSize,
    /// Fails when volume of a single charge is larger than capacity of a module it's loaded into.
    ChargeVolume,
    // Rigs
    /// Fails when fit has more rigs than ship has rig slots.
    RigSlotCount,
    /// Fails when rigs take more calibration than ship can produce.
    Calibration,
    /// Ships and rigs specify rig size; when those mismatch, this validation fails for rigs.
    RigSize,
    // Services
    /// Fails when fit has more services than ship/structure has service slots.
    ServiceSlotCount,
    // T3 subsystems/stances
    /// Fails when fit has more subsystems than ship has subsystem slots.
    SubsystemSlotCount,
    /// Fails when multiple subsystems attempt to take the same slot.
    SubsystemSlotIndex,
    /// Fails when a ship which can't have a stance but has one.
    ShipStance,
    // Drones
    /// Fails when drones take more volume than ship's drone bay has.
    DroneBay,
    /// Fails when fit has more in-space drones than ship supports.
    LaunchedDroneCount,
    /// Fails when in-space drones take more bandwidth than ship provides.
    DroneBandwidthCurrent,
    /// Fails when in-space drones take more bandwidth than ship can provide.
    ///
    /// It passes when total drone bandwidth is not above max in fit's current state, or with
    /// player-controllable bandwidth reduction items (nullifiers, warp core stabilizers) disabled.
    DroneBandwidthPotential,
    /// Fails when fit has any drones when ship supports none.
    UnlaunchableDroneSlot,
    /// Fails when fit has any drones which take more bandwidth than ship can provide (potential
    /// bandwidth, like in the potential drone bandwidth validation).
    UnlaunchableDroneBandwidth,
    /// Ship can limit which drone groups can be put into its drone bay. If it does, and drones from
    /// mismatching groups are fit, this validation fails for those drones.
    DroneGroup,
    // Fighters
    /// Fails when all fighters, regardless of their state, take more volume than ship's fighter bay
    /// has.
    FighterBayAll,
    /// Fails when fighters which are strictly in "in bay" state (not loaded into tubes) take more
    /// volume than ship's fighter bay has.
    FighterBayInbay,
    /// Fails when fit has more in-space fighters than ship supports.
    LaunchedFighterCount,
    /// Fails when fit has more in-space heavy fighters than ship supports.
    LaunchedHeavyFighterCount,
    /// Fails when fit has more in-space light fighters than ship supports.
    LaunchedLightFighterCount,
    /// Fails when fit has more in-space support fighters than ship supports.
    LaunchedSupportFighterCount,
    /// Fails when fit has more in-space standup heavy fighters than ship supports.
    LaunchedStHeavyFighterCount,
    /// Fails when fit has more in-space standup light fighters than ship supports.
    LaunchedStLightFighterCount,
    /// Fails when fit has more in-space standup support fighters than ship supports.
    LaunchedStSupportFighterCount,
    /// Fails when fit has any fighters when ship supports none.
    UnlaunchableFighter,
    /// Fails when fit has any heavy fighters when ship supports none.
    UnlaunchableHeavyFighter,
    /// Fails when fit has any light fighters when ship supports none.
    UnlaunchableLightFighter,
    /// Fails when fit has any support fighters when ship supports none.
    UnlaunchableSupportFighter,
    /// Fails when fit has any standup heavy fighters when ship supports none.
    UnlaunchableStHeavyFighter,
    /// Fails when fit has any standup light fighters when ship supports none.
    UnlaunchableStLightFighter,
    /// Fails when fit has any standup support fighters when ship supports none.
    UnlaunchableStSupportFighter,
    /// Fails for fighter squads which have more fighters than squad supports.
    FighterSquadSize,
    // Projection, destination side
    /// Fails when any modules are active but their activation is blocked (e.g. scrambled MWDs).
    ActivationBlocked,
    /// Fails when any items have running effects which are stopped by external factors (e.g.
    /// scrambled fighter MWD).
    EffectStopper,
    /// When a cloak is active and something blocks it (weather, modules incompatible with cloaking
    /// like sieges, multiple cloaks fit to ship), this validation fails.
    CloakingBlocked,
    // Projection, source side
    /// Fails when item defines which targets it can be applied to, but some of its targets do not
    /// belong to it.
    ProjecteeFilter,
    /// Fails when item is marked as assistive, and is applied to a target which is immune to
    /// assistance.
    AssistImmunity,
    /// Fails when item is marked as offensive, and is applied to a target which is immune to
    /// offense.
    OffenseImmunity,
    /// Fails when item's effect can be resisted, and is applied to a target which completely
    /// resists its effect.
    ResistImmunity,
    // Sec zone
    /// Fails when some items are not allowed to be fitted in current sol security zone.
    SecZoneFitted,
    /// Fails when some items are not allowed to be online in current sol security zone.
    SecZoneOnline,
    /// Fails when some items are not allowed to be active in current sol security zone.
    SecZoneActive,
    /// Fails when fit has items which cannot be onlined in current sol security zone.
    SecZoneUnonlineable,
    /// Fails when fit has items which cannot be activated in current sol security zone.
    SecZoneUnactivable,
    /// Fails when some effects are not allowed to run in current sol security zone.
    SecZoneEffect,
}
impl ValKind {
    /// Every validation, in declaration order.
    pub const ALL: [Self; std::mem::variant_count::<Self>()] = [
        // Generic
        Self::NotLoadedItem,
        Self::ItemKind,
        Self::SkillReqs,
        Self::EffectCharges,
        Self::EffectDuration,
        // Implants/boosters
        Self::ImplantSlotIndex,
        Self::BoosterSlotIndex,
        // Shared between mod-alike items
        Self::CpuOptimistic,
        Self::CpuPessimistic,
        Self::PowergridOptimistic,
        Self::PowergridPessimistic,
        Self::ShipLimit,
        Self::MaxGroupFitted,
        Self::MaxGroupOnline,
        Self::MaxGroupActive,
        Self::MaxTypeFitted,
        Self::ItemVsShipKind,
        // Modules
        Self::HighSlotCount,
        Self::MidSlotCount,
        Self::LowSlotCount,
        Self::TurretSlotCount,
        Self::LauncherSlotCount,
        Self::ModuleState,
        Self::CapitalModule,
        Self::OverloadSkill,
        Self::UnusableCap,
        // Charges
        Self::ChargeGroup,
        Self::ChargeSize,
        Self::ChargeVolume,
        // Rigs
        Self::RigSlotCount,
        Self::Calibration,
        Self::RigSize,
        // Services
        Self::ServiceSlotCount,
        // T3 subsystems/stances
        Self::SubsystemSlotCount,
        Self::SubsystemSlotIndex,
        Self::ShipStance,
        // Drones
        Self::DroneBay,
        Self::LaunchedDroneCount,
        Self::DroneBandwidthCurrent,
        Self::DroneBandwidthPotential,
        Self::UnlaunchableDroneSlot,
        Self::UnlaunchableDroneBandwidth,
        Self::DroneGroup,
        // Fighters
        Self::FighterBayAll,
        Self::FighterBayInbay,
        Self::LaunchedFighterCount,
        Self::LaunchedHeavyFighterCount,
        Self::LaunchedLightFighterCount,
        Self::LaunchedSupportFighterCount,
        Self::LaunchedStHeavyFighterCount,
        Self::LaunchedStLightFighterCount,
        Self::LaunchedStSupportFighterCount,
        Self::UnlaunchableFighter,
        Self::UnlaunchableHeavyFighter,
        Self::UnlaunchableLightFighter,
        Self::UnlaunchableSupportFighter,
        Self::UnlaunchableStHeavyFighter,
        Self::UnlaunchableStLightFighter,
        Self::UnlaunchableStSupportFighter,
        Self::FighterSquadSize,
        // Projection, destination side
        Self::ActivationBlocked,
        Self::EffectStopper,
        Self::CloakingBlocked,
        // Projection, source side
        Self::ProjecteeFilter,
        Self::AssistImmunity,
        Self::OffenseImmunity,
        Self::ResistImmunity,
        // Sec zone
        Self::SecZoneFitted,
        Self::SecZoneOnline,
        Self::SecZoneActive,
        Self::SecZoneUnonlineable,
        Self::SecZoneUnactivable,
        Self::SecZoneEffect,
    ];
}
