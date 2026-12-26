use crate::{
    Value,
    rd::RAttrId,
    stats::StatRounding,
    svc::{
        Calc, SvcCtx,
        vast::shared::{get_optimistic_val, get_pessimistic_val},
    },
    ud::UItemId,
};

/// Returns None if item is not loaded.
pub(super) fn get_rounded_val(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    attr_rid: Option<RAttrId>,
    rounding: StatRounding,
) -> Option<Value> {
    match rounding {
        StatRounding::Optimistic => get_optimistic_val(ctx, calc, item_uid, attr_rid),
        StatRounding::Pessimistic => get_pessimistic_val(ctx, calc, item_uid, attr_rid),
    }
}
