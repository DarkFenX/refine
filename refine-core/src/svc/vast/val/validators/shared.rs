use crate::{
    PValue, Value,
    rd::RAttrId,
    svc::{SvcCtx, calc::Calc},
    ud::UItemId,
};

pub(super) fn get_max_resource(
    ctx: &SvcCtx,
    calc: &mut Calc,
    max_item_uid: Option<UItemId>,
    max_attr_rid: Option<RAttrId>,
) -> Option<Value> {
    calc.get_item_oattr_afb_oextra(ctx, max_item_uid?, max_attr_rid, Value::ZERO)
}

pub(super) fn is_use_within_max(used: Value, max: Value) -> bool {
    // Max value can be a result of multiplications, whose float errors scale with its magnitude, so
    // the tolerance is relative
    used <= max + (max.abs() * PValue::FLOAT_TOLERANCE).into_value()
}
