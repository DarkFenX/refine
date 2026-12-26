use crate::{
    PValue, Value,
    rd::REffect,
    svc::{
        EffectSpec, SvcCtx,
        calc::{Calc, CalcItemView},
    },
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
    // Discard zero / negative cycle duration as invalid
    match val > Value::FLOAT_TOLERANCE {
        true => Some(PValue::from_f64_unchecked(val.into_f64() / 1000.0)),
        false => None,
    }
}
