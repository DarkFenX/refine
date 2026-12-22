use crate::{
    ad::AItemId,
    rd::RAttrId,
    svc::calc::{CalcOp, CtxModifier},
    ud::UItemId,
    util::DenseId,
};

const BITS_AFFECTOR: u32 = 32;
const BITS_ATTR: u32 = 26;
const BITS_OP: u32 = 5;
const BITS_SKILL: u32 = 1;
const SHIFT_OP: u32 = BITS_SKILL;
const SHIFT_ATTR: u32 = SHIFT_OP + BITS_OP;
const SHIFT_AFFECTOR: u32 = SHIFT_ATTR + BITS_ATTR;
// Compile-time checks
const _: () = assert!(BITS_AFFECTOR + BITS_ATTR + BITS_OP + BITS_SKILL == u64::BITS);
const _: () = assert!(size_of::<UItemId>() * 8 <= BITS_AFFECTOR as usize);
const _: () = assert!(size_of::<AItemId>() * 8 <= BITS_AFFECTOR as usize);
const _: () = assert!(std::mem::variant_count::<CalcOp>() <= 1 << BITS_OP);
// Attribute part holds index + 1, so the highest index is 1 less than the highest value of the part
pub(crate) const CALC_MAX_ATTR_INDEX: usize = (1 << BITS_ATTR) - 2;

/// This is an auxiliary entity to make sure that overlapping modifications are not applied. We can
/// only guess what's in actual key in EVE, and what we have here is based on observations and
/// common sense. For EVE scenarios which prompt for existence of key and what's in it, see tests in
/// test_similar_modifiers.py
///
/// Since skills affect only items on fit they belong to, just their type ID is sufficient to tell
/// them apart. Due to that, only type ID is used as skill identity here.
///
/// Layout, highest-to-lowest:
/// - 32 bits: affector ID
/// - 26 bits: attribute ID
/// - 5 bits: operator
/// - 1 bit: skill flag
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) struct CalcModificationKey(u64);
impl CalcModificationKey {
    pub(in crate::svc::calc) fn from_item(item_uid: UItemId, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        Self::pack(item_uid.into_raw(), false, attr_rid, op)
    }
    pub(in crate::svc::calc) fn from_skill(type_aid: AItemId, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        Self::pack(type_aid.into_i32().cast_unsigned(), true, attr_rid, op)
    }
    pub(in crate::svc::calc) fn from_cmod(cmod: &CtxModifier) -> Self {
        cmod.rmod.get_modification_key()
    }
    #[inline(always)]
    fn pack(affector: u32, affector_is_skill: bool, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        // No attribute is 0, attributes are shifted by 1
        let attr = match attr_rid {
            Some(attr_rid) => attr_rid.index() as u64 + 1,
            None => 0,
        };
        Self(
            (affector as u64) << SHIFT_AFFECTOR
                | attr << SHIFT_ATTR
                | (op as u64) << SHIFT_OP
                | affector_is_skill as u64,
        )
    }
}
