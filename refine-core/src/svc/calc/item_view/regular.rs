use super::CalcItemView;
use crate::{
    Value,
    rd::RAttrId,
    svc::{SvcCtx, calc::Calc},
    ud::UItemId,
};

impl CalcItemView for UItemId {
    #[inline(always)]
    fn get_item_uid(self) -> UItemId {
        self
    }
    #[inline(always)]
    fn get_charge_uid(self, ctx: &SvcCtx) -> Option<UItemId> {
        ctx.u_data.items.get(self).get_charge_uid()
    }
    #[inline(always)]
    fn get_oattr_ffb_l1(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value {
        calc.get_item_oattr_ffb_l1(ctx, self, attr_rid, fallback)
    }
    #[inline(always)]
    fn get_oattr_ffb_l2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value {
        calc.get_item_oattr_ffb_l2(ctx, self, attr_rid, fallback)
    }
    #[inline(always)]
    fn get_oattr_afb_ol2(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        calc.get_item_oattr_afb_ol2(ctx, self, attr_rid, fallback)
    }
    #[inline(always)]
    fn get_oattr_ol2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>) -> Option<Value> {
        calc.get_item_oattr_ol2(ctx, self, attr_rid)
    }
}
