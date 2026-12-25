use crate::{
    ad::AAttrId,
    nd::{NAttr, NAttrRounding, NAttrRoundingMode},
};

const ATTR_AID: AAttrId = AAttrId::POWER_OUTPUT;

pub(in crate::nd::attr) fn mk_n_attr() -> NAttr {
    NAttr {
        aid: ATTR_AID,
        rounding: Some(NAttrRounding {
            digits: 2,
            mode_default: NAttrRoundingMode::HalfUp,
            mode_pessimistic: NAttrRoundingMode::HalfDown,
        }),
        ..
    }
}
