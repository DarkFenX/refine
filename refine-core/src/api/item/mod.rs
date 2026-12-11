pub use item::{FitItemAutodetectAddError, FitItemGetError, FleetItemGetError, Item, ItemGetError, ItemRemoveError};
pub use item_autocharge::{Autocharge, AutochargeGetError};
pub use item_booster::{Booster, BoosterGetError, SideEffect, SideEffectGetError, SideEffectIter, SideEffectStr};
pub use item_character::{Character, CharacterGetError};
pub use item_charge::{Charge, ChargeGetError};
pub use item_drone::{Drone, DroneGetError};
pub use item_fighter::{Ability, AbilityGetError, AbilityIter, Fighter, FighterGetError};
pub use item_fw_effect::{FwEffect, FwEffectGetError};
pub use item_implant::{Implant, ImplantGetError};
pub use item_module::{Module, ModuleAddError, ModuleGetError};
pub use item_proj_effect::{ProjEffect, ProjEffectGetError};
pub use item_rig::{Rig, RigAddError, RigGetError};
pub use item_service::{Service, ServiceAddError, ServiceGetError};
pub use item_ship::{Ship, ShipGetError};
pub use item_skill::{Skill, SkillAddError, SkillGetError, SkillTypeIdSetError};
pub use item_stance::{Stance, StanceGetError};
pub use item_subsystem::{Subsystem, SubsystemGetError};
pub use item_sw_effect::{SwEffect, SwEffectGetError};
pub(in crate::api) use shared::get_ship_rib;
pub use shared::{
    AttrMutateRawError, DormantMutation, EffectiveMutation, FullMAttr, FullMAttrGetError, FullMAttrIter,
    FullMAttrValueSetError, Mutation, MutationAddError, Proj, ProjAddError, ProjGetError, ProjIter, RangedProj,
    RangedProjIter, RawMAttr, RawMAttrGetError, RawMAttrIter,
};
pub use stats::{ItemStats, ItemStatsCommon, SwitchedItemStats};
pub(in crate::api) use traits::ItemSealed;
pub use traits::{
    ItemAllModifiersIterError, ItemAttrGetError, ItemAttrModifiersIterError, ItemAttrsIterError, ItemCommon,
    ItemEffectsIterError, StatItemAppliedError, StatItemError,
};

mod item;
mod item_autocharge;
mod item_booster;
mod item_character;
mod item_charge;
mod item_drone;
mod item_fighter;
mod item_fw_effect;
mod item_implant;
mod item_module;
mod item_proj_effect;
mod item_rig;
mod item_service;
mod item_ship;
mod item_skill;
mod item_stance;
mod item_subsystem;
mod item_sw_effect;
mod shared;
mod stats;
mod traits;
