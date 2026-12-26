use crate::{
    Value,
    ad::{AAttr, AAttrId},
    nd::{N_ATTR_MAP, NAttrRounding},
    rd::RAttrId,
    util::RMap,
};

/// Represents a dogma attribute.
///
/// An attribute carries just properties which govern how modified attribute values are calculated.
/// Values themselves are stored elsewhere as plain numbers.
pub(crate) struct RAttr {
    pub(crate) rid: RAttrId,
    pub(crate) aid: AAttrId,
    pub(crate) penalizable: bool,
    pub(crate) hig: bool,
    pub(crate) def_val: Value,
    pub(crate) rounding: Option<NAttrRounding>,
    pub(crate) min_attr_rid: Option<RAttrId>,
    pub(crate) max_attr_rid: Option<RAttrId>,
    pub(crate) buff_str_attr_rid: Option<RAttrId>,
    // Affector attribute of some local raw modifier template
    pub(crate) local_rmt_affector: bool,
    // Attributes whose values on the same item are calculated using value of this attribute
    // directly, not via modifiers
    pub(crate) dependent_attr_rids: Box<[RAttrId]>,
}
impl RAttr {
    /// Removes float error from a value which should already have precision of the attribute, e.g.
    /// from a sum of rounded values.
    ///
    /// Ignores rounding mode of the attribute, so it is not suitable for rounding its values.
    pub(crate) fn float_unerr_round(&self, value: Value) -> Value {
        match self.rounding {
            Some(rounding) => value.rounded_to_digits(rounding.digits),
            None => value,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RAttr {
    pub(in crate::rd::data) fn from_a_attr(attr_r_id: RAttrId, a_attr: &AAttr) -> Self {
        let n_attr = N_ATTR_MAP.get(&a_attr.id);
        Self {
            rid: attr_r_id,
            aid: a_attr.id,
            local_rmt_affector: false,
            penalizable: a_attr.penalizable,
            hig: a_attr.hig,
            def_val: Value::from_a_value(a_attr.def_val),
            rounding: n_attr.and_then(|n_attr| n_attr.rounding),
            // Fields which depend on data not available during instantiation
            min_attr_rid: Default::default(),
            max_attr_rid: Default::default(),
            buff_str_attr_rid: Default::default(),
            dependent_attr_rids: Default::default(),
        }
    }
    pub(in crate::rd::data) fn fill_runtime(
        &mut self,
        a_attrs: &RMap<AAttrId, AAttr>,
        attr_aid_rid_map: &RMap<AAttrId, RAttrId>,
    ) {
        let n_attr = N_ATTR_MAP.get(&self.aid);
        let a_attr = a_attrs.get(&self.aid).unwrap();
        self.min_attr_rid = a_attr
            .min_attr_id
            .and_then(|attr_aid| attr_aid_rid_map.get(&attr_aid))
            .copied();
        self.max_attr_rid = a_attr
            .max_attr_id
            .and_then(|attr_aid| attr_aid_rid_map.get(&attr_aid))
            .copied();
        self.buff_str_attr_rid = n_attr
            .and_then(|n_attr| n_attr.buff_str_attr_aid)
            .and_then(|attr_aid| attr_aid_rid_map.get(&attr_aid))
            .copied();
    }
}
