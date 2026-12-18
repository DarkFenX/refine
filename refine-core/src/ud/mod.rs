//! User data.
//!
//! Actually contains lots of non-user data for fast access to it, but primary role is still to
//! store user data, so it is called like that.

pub(crate) use container::UEntityContainer;
pub(crate) use data::UData;
pub(crate) use datae_access::ProjecteeUidError;
pub use fit::FitId;
pub(crate) use fit::{UFit, UFitId, UFits, UItemVec, UItemVecShiftDir};
pub use fleet::FleetId;
pub(crate) use fleet::{UFleet, UFleetId, UFleets};
pub use item::{FighterCountInfo, ItemId};
pub(crate) use item::{
    ItemMutationData, UAttrMutationRequest, UAutocharge, UAutocharges, UBooster, UCharacter, UCharge, UDrone,
    UEffectModes, UEffectUpdates, UFighter, UFitSkill, UFitSkills, UFwEffect, UImplant, UItem, UItemId,
    UItemMutationRequest, UItems, ULoadedItemView, UModule, UPhysics, UProjData, UProjEffect, UProjs, URig, UService,
    UShip, UShipKind, USkillKey, UStance, USubsystem, USwEffect, UUnifiedItemKey,
};

mod container;
mod data;
mod datae_access;
pub(crate) mod err;
mod fit;
mod fleet;
mod item;
