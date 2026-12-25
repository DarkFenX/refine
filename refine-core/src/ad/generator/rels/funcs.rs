use crate::{
    ad::{AAttrId, generator::rels::KeyPart},
    ed::{EAttrId, EFloat},
    nd::N_ATTR_MAP,
};

// Since static EVE data is full of dead references to various entities with value 0, I assume it
// stands for "no reference". Just in case, consider all values which round to that as "no
// reference" as well
pub(super) fn attr_val_to_fk(val: EFloat) -> Option<KeyPart> {
    let fk = KeyPart::from_f64_rounded(val.into_f64());
    if fk == KeyPart::from_i32(0) {
        return None;
    }
    Some(fk)
}

pub(super) fn is_item_list_id_attr(attr_eid: EAttrId) -> bool {
    N_ATTR_MAP
        .get(&AAttrId::from_eid(attr_eid))
        .is_some_and(|n_attr| n_attr.adg_is_item_list_id)
}

pub(super) fn is_buff_id_attr(attr_eid: EAttrId) -> bool {
    N_ATTR_MAP
        .get(&AAttrId::from_eid(attr_eid))
        .is_some_and(|n_attr| n_attr.buff_str_attr_aid.is_some())
}
