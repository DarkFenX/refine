use super::CalcItemView;
use crate::{
    Value,
    rd::RAttrId,
    svc::{
        SvcCtx,
        calc::{Calc, CalcAttrVals, ModSource},
    },
    ud::UItemId,
};

/// Leaves out modifiers which come from the charge. Values are not cached.
#[derive(Copy, Clone)]
pub(crate) struct ItemWithoutCharge {
    item_uid: UItemId,
    charge_uid: UItemId,
}
impl ItemWithoutCharge {
    pub(crate) fn try_new(ctx: &SvcCtx, item_uid: UItemId) -> Option<Self> {
        let charge_uid = ctx.u_data.items.get(item_uid).get_charge_uid()?;
        // Charge which is not loaded does not modify anything, regular values can be used
        if !ctx.u_data.items.get(charge_uid).is_loaded() {
            return None;
        }
        Some(Self { item_uid, charge_uid })
    }
    fn get_oattr(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>) -> Option<CalcAttrVals> {
        calc.get_item_oattr_ofull_filtered(
            ctx,
            self.item_uid,
            attr_rid,
            |src| !matches!(src, ModSource::Item(espec) if espec.item_uid == self.charge_uid),
        )
    }
}
impl CalcItemView for ItemWithoutCharge {
    fn get_item_uid(self) -> UItemId {
        self.item_uid
    }
    fn get_charge_uid(self, _ctx: &SvcCtx) -> Option<UItemId> {
        None
    }
    fn get_oattr_ffb_l1(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value {
        self.get_oattr(ctx, calc, attr_rid)
            .map_or(fallback, |cval| cval.modified_l1)
    }
    fn get_oattr_ffb_l2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>, fallback: Value) -> Value {
        self.get_oattr(ctx, calc, attr_rid)
            .map_or(fallback, |cval| cval.modified_l2)
    }
    fn get_oattr_afb_ol2(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        attr_rid: Option<RAttrId>,
        fallback: Value,
    ) -> Option<Value> {
        match attr_rid {
            Some(..) => self.get_oattr(ctx, calc, attr_rid).map(|cval| cval.modified_l2),
            None => match ctx.u_data.items.get(self.item_uid).is_loaded() {
                true => Some(fallback),
                false => None,
            },
        }
    }
    fn get_oattr_ol2(self, ctx: &SvcCtx, calc: &mut Calc, attr_rid: Option<RAttrId>) -> Option<Value> {
        self.get_oattr(ctx, calc, attr_rid).map(|cval| cval.modified_l2)
    }
}
