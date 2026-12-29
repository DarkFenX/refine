use crate::{
    rd::RAttrId,
    svc::calc::{BrainSource, CalcOp},
    ud::UItemId,
    util::DenseId,
};

/// Defines how a modification interacts with other modifications of the same attribute.
pub(in crate::svc::calc) enum CalcModificationRole {
    Brain(BrainSource),
    Regular(CalcModificationKey),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Key
////////////////////////////////////////////////////////////////////////////////////////////////////
const BITS_AFFECTOR: u32 = 32;
const BITS_ATTR: u32 = 27;
const BITS_OP: u32 = 5;
const SHIFT_ATTR: u32 = BITS_OP;
const SHIFT_AFFECTOR: u32 = SHIFT_ATTR + BITS_ATTR;
// Compile-time checks
const _: () = assert!(BITS_AFFECTOR + BITS_ATTR + BITS_OP == u64::BITS);
const _: () = assert!(size_of::<UItemId>() * 8 <= BITS_AFFECTOR as usize);
const _: () = assert!(std::mem::variant_count::<CalcOp>() <= 1 << BITS_OP);
// Attribute part holds index + 1, so the highest index is 1 less than the highest value of the part
pub(crate) const CALC_MAX_ATTR_INDEX: usize = (1 << BITS_ATTR) - 2;

/// This is an auxiliary entity to make sure that overlapping modifications are not applied: in EVE,
/// an attribute of an item can be used just once per operator. For EVE scenarios, see tests in
/// attr_calc/similar_modifiers.
///
/// Skills and implants have no key, since they are combined in another way, see brain-related
/// types.
///
/// Layout, highest-to-lowest:
/// - 32 bits: affector item ID
/// - 27 bits: attribute ID
/// - 5 bits: operator
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) struct CalcModificationKey(u64);
impl CalcModificationKey {
    #[inline(always)]
    pub(in crate::svc::calc) fn new(item_uid: UItemId, attr_rid: Option<RAttrId>, op: CalcOp) -> Self {
        // No attribute is 0, attributes are shifted by 1
        let attr = match attr_rid {
            Some(attr_rid) => attr_rid.index() as u64 + 1,
            None => 0,
        };
        Self((item_uid.into_raw() as u64) << SHIFT_AFFECTOR | attr << SHIFT_ATTR | op as u64)
    }
}
