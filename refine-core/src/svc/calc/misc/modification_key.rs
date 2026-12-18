use crate::{
    ad::AItemId,
    rd::RAttrId,
    svc::calc::{CalcOp, CtxModifier},
    ud::UItemId,
    util::DenseId,
};

/// This is an auxiliary entity to make sure that overlapping modifications are not applied. We can
/// only guess what's in actual key in EVE, and what we have here is based on observations and
/// common sense. For EVE scenarios which prompt for existence of key and what's in it, see tests in
/// test_similar_modifiers.py
///
/// Since skills affect only items on fit they belong to, just their type ID is sufficient to tell
/// them apart. Due to that, only type ID is used as skill identity here.
///
/// Layout is:
/// - 32 bits: affector ID;
/// - 26 bits: attribute ID;
/// - 5 bits: operator;
/// - 1 bit: skill flag.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) struct CalcModificationKey(u64);
impl CalcModificationKey {
    pub(in crate::svc::calc) fn from_item(item_uid: UItemId, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        Self::pack(item_uid.into_raw(), false, attr_rid, op)
    }
    pub(in crate::svc::calc) fn from_skill(type_aid: AItemId, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        Self::pack(type_aid.into_i32() as u32, true, attr_rid, op)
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
        Self((affector as u64) << 32 | attr << 6 | (op as u64) << 1 | affector_is_skill as u64)
    }
}
