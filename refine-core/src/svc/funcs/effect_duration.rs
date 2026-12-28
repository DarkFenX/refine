use crate::{
    PValue, Value,
    rd::{RAttrId, REffect},
    svc::{
        EffectSpec, SvcCtx,
        calc::{Calc, CalcItemView},
    },
    ud::UItemId,
};

pub(in crate::svc) fn get_espec_duration_s(ctx: &SvcCtx, calc: &mut Calc, espec: EffectSpec) -> Option<PValue> {
    let effect = ctx.u_data.get_rd().get_effect_by_rid(espec.effect_rid);
    get_effect_duration_s(ctx, calc, espec.item_uid, effect)
}

pub(crate) fn get_effect_duration_s<V>(ctx: &SvcCtx, calc: &mut Calc, view: V, effect: &REffect) -> Option<PValue>
where
    V: CalcItemView,
{
    let val = view.get_oattr_ol2(ctx, calc, effect.duration_attr_rid)?;
    match is_duration_valid(val) {
        true => Some(PValue::from_f64_unchecked(val.into_f64() / 1000.0)),
        false => None,
    }
}

pub(in crate::svc) fn is_duration_attr_valid(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    duration_attr_rid: RAttrId,
) -> bool {
    is_duration_valid(calc.get_item_oattr_ffb_l2(ctx, item_uid, Some(duration_attr_rid), Value::ZERO))
}

fn is_duration_valid(val: Value) -> bool {
    // Discard zero / negative cycle duration as invalid
    val > Value::FLOAT_TOLERANCE
}
