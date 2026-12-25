use crate::{ad::AAttrId, nd::NAttr};

const ATTR_AID: AAttrId = AAttrId::WARFARE_BUFF1_ID;

pub(in crate::nd::attr) fn mk_n_attr() -> NAttr {
    NAttr {
        aid: ATTR_AID,
        buff_str_attr_aid: Some(AAttrId::WARFARE_BUFF1_VAL),
        ..
    }
}
