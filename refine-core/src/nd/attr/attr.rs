use super::rounding::NAttrRounding;
use crate::ad::{AAttr, AAttrId};

pub(crate) type NAttrMaker = fn() -> AAttr;

pub(crate) struct NAttr {
    /// Adapted data attribute ID
    pub(crate) aid: AAttrId,
    // Fields related to adapted data generation
    pub(crate) adg_make_attr_fn: Option<NAttrMaker> = None,
    pub(crate) adg_is_item_list_id: bool = false,
    // General info which is not available elsewhere
    pub(crate) rounding: Option<NAttrRounding> = None,
    /// Attribute with strength of the buff whose ID is stored in this attribute
    pub(crate) buff_str_attr_aid: Option<AAttrId> = None,
}
