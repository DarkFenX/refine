use crate::{
    Value,
    rd::RAttrId,
    svc::{SvcCtx, calc::Calc},
    ud::UItemId,
};

pub(crate) trait CalcItemView: Copy {
    fn get_item_uid(self) -> UItemId;
    /// For code which does not read attributes through a view. Panics if view is not a regular one,
    /// since such code would silently use wrong values.
    fn expect_regular(self) -> UItemId;
    fn get_oattr_ffb_l1(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value;
    fn get_oattr_ffb_l2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value;
    fn get_oattr_ol2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>) -> Option<Value>;
}
