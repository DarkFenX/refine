use crate::{
    Value,
    rd::RAttrId,
    svc::{Calc, SvcCtx},
    ud::UItemId,
};

// Getters of values which are rounded, return None if item is not loaded
#[inline]
pub(in crate::svc::vast) fn get_optimistic_val(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    attr_rid: Option<RAttrId>,
) -> Option<Value> {
    calc.get_item_oattr_afb_ol2(ctx, item_uid, attr_rid, Value::ZERO)
}
#[inline]
pub(in crate::svc::vast) fn get_pessimistic_val(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    attr_rid: Option<RAttrId>,
) -> Option<Value> {
    let Some(attr_rid) = attr_rid else {
        return get_optimistic_val(ctx, calc, item_uid, attr_rid);
    };
    let cval = calc.get_item_attr_rfull(ctx, item_uid, attr_rid).ok()?;
    Some(match ctx.u_data.get_rd().get_attr_by_rid(attr_rid).rounding {
        // Nothing is applied after L1 value, dev checks ensure that
        Some(rounding) => rounding.round_pessimistic(cval.modified_l1),
        None => cval.modified_l2,
    })
}

pub(in crate::svc::vast) fn float_unerr_round(ctx: &SvcCtx, attr_rid: Option<RAttrId>, value: Value) -> Value {
    match attr_rid {
        Some(attr_rid) => ctx.u_data.get_rd().get_attr_by_rid(attr_rid).float_unerr_round(value),
        None => value,
    }
}
