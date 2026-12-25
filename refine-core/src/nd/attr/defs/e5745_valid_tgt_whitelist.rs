use crate::{ad::AAttrId, nd::NAttr};

const ATTR_AID: AAttrId = AAttrId::VALID_TGT_WHITELIST;

pub(in crate::nd::attr) fn mk_n_attr() -> NAttr {
    NAttr {
        aid: ATTR_AID,
        adg_is_item_list_id: true,
        ..
    }
}
