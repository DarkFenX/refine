//! Attribute calculation service
//!
//! Calculator consists of a set of registers which serve two main purposes: 1) when an attribute is
//! being calculated - they tell what modifies it and how, and 2) when an attribute's value changes,
//! they tell which attributes rely on this one, to force their recalculation too. But since
//! relations between attributes are complex, there are multiple registers which handle it.
//!
//! - Standard register - primary register which provides data on modifiers and items affected by
//!   them;
//! - Buff register - collects data about buff modifiers which rely on on-item attributes to define
//!   buff type;
//! - Dependency register - tracks direct dependencies between attribute values, which cannot be
//!   tracked otherwise;
//! - Revision register - keeps track of custom modifiers which depend on various events not related
//!   to attribute changes, and whenever significant events happen, forces recalculation of
//!   attribute values it modifies. Custom ancillary armor repairer modifier uses this register.
//! - Skill register - keeps what is needed to use skills of a fit in calculations. What skills
//!   affect is not registered: it is the same for all fits, and is a part of the data source.
//! - Projection register - keeps info about projection range between various projectable items.
//!
//! Items which are guaranteed to have the same attribute values (e.g. guns of the same type, with
//! the same charge and in the same state) are called twins. They share calculated values, so those
//! are calculated and cleared just once for all of them.
//!
//! **Twin keys have to follow calculator rules.** Values of an item can depend only on what
//! `TwinKey` holds: fit, item kind, type, state and effect modes of the item, the same for its
//! charge or container, and count of fighters in a squad. Whenever values start to depend on
//! anything else about an item (a setting, a relation to another item, an item-specific
//! postprocessor), add it to the key, or keep such items from having twins, like ones something is
//! projected onto. The dev consistency check recalculates values of every twin and compares them
//! with the shared ones.
//!
//! Next, there are a few scenarios on how those registers are used:
//!
//! - Effects with regular modifiers: those use standard register to provide info for both
//!   directions: finding modifiers which affect an attr on an item, and finding items which are
//!   affected by a modifier.
//! - Attribute value caps/limits: they are using dependency register, and relation between a
//!   limiting attribute and a limited attribute is registered during calculation of the limited
//!   attribute. Relation is removed only when item is unloaded;
//! - Custom ancillary repairer modifier: uses revision register to clear rep amount attribute
//!   whenever it loads/unloads paste as its charge;
//! - Custom AB/MWD modifier: uses dependency register to establish relationship between ship speed,
//!   ship mass, prop speed boost, and prop thrust during modifier calculation. This relationship is
//!   removed whenever ship or prop is removed, or when effect/modifier is stopped.

use accum::{AttrValInfo, ModAccumFast, ModAccumInfo};
use brain::{Brain, BrainSource, SkillModTable, SkillRegister, SkillStatus, get_possible_brain_vals};
pub(crate) use calc::Calc;
pub(crate) use calce_misc::CalcAffectorAttr;
pub(in crate::svc) use calce_twins::CalcTwinsId;
pub(crate) use item_view::{CalcItemView, ItemWithoutCharge};
use misc::{
    ActiveLocations, CalcModification, CalcModificationKey, CalcModificationRole, CalcValueKind, ItemAttrPostproc,
    LocationKind,
};
pub use misc::{Affector, Modification, Op};
pub(crate) use misc::{CALC_MAX_ATTR_INDEX, CalcAttrVals, CalcModInfoAffector};
use modifier::{
    AffecteeFilter, AggrKey, AggrMode, CtxItemModifier, CtxModKey, CtxModifier, ItemAddRemoveReviser, ItemModAffector,
    ItemModTemplateAffector, Location, ModAffector, ModContext, ModStrength, ModifierKind, RawItemModTemplate,
    RawItemModifier, RawModBinding, RawModBody, RawModId, RawModIdKind, RawModItemDependentError, RawModSlot,
    RawModifier, RawSkillModTemplate,
};
pub(crate) use modifier::{CalcCustomModifier, CalcOp, ModSource};
pub(crate) use pregen::RawModTemplates;
use pregen::{NormalModTemplateId, SkillModTemplateId};
use skill::SkillStrId;
pub(crate) use skill::{SkillAttrCalc, SkillView};

mod accum;
mod brain;
mod calc;
mod calce_attr;
mod calce_maintain;
mod calce_misc;
mod calce_modgen;
mod calce_override;
mod calce_reactive;
mod calce_skill;
mod calce_twins;
mod item_view;
mod misc;
mod modifier;
mod pregen;
mod registers;
mod skill;
