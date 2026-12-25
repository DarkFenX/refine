use crate::{
    Value,
    svc::{
        AttrSpec, SvcCtx,
        calc::{AttrValInfo, Calc, CalcAttrVals, ItemAttrPostproc},
    },
    ud::UItemId,
};

impl Calc {
    /// Makes an attribute have a value, whatever it would be otherwise.
    ///
    /// It stays with an item until it is unloaded.
    pub(in crate::svc) fn override_attr_value(&mut self, ctx: &SvcCtx, aspec: AttrSpec, value: Value) {
        // Items which are not loaded have no values
        if self.attrs.get_item_attr_data(aspec.item_uid).is_none() {
            return;
        }
        if self.overrides.insert(aspec, value).is_none() {
            self.attrs.separate_from_twins(aspec.item_uid);
            let item_attr_data = self.attrs.get_item_attr_data_mut(aspec.item_uid).unwrap();
            item_attr_data.reg_postproc(aspec.attr_rid, ItemAttrPostproc::Override);
        }
        self.force_attr_postproc_recalc(ctx, aspec);
    }
    pub(super) fn clear_value_overrides(&mut self, item_uid: UItemId) {
        if !self.overrides.is_empty() {
            self.overrides.retain(|aspec, _| aspec.item_uid != item_uid);
        }
    }
    pub(super) fn postproc_override_fast(&self, aspec: AttrSpec, mut val: CalcAttrVals) -> CalcAttrVals {
        let value = self.get_value_override(aspec);
        val.modified_l1 = value;
        val.modified_l2 = value;
        val
    }
    pub(super) fn postproc_override_info(&self, aspec: AttrSpec) -> AttrValInfo {
        // Empty info with just value for overrides
        AttrValInfo::new(self.get_value_override(aspec))
    }
    fn get_value_override(&self, aspec: AttrSpec) -> Value {
        // Unwrap, since there is an override for as long as the postprocessor is registered
        *self.overrides.get(&aspec).unwrap()
    }
}
