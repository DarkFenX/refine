use crate::{
    PValue, UnitInterval, Value,
    ad::AItemId,
    svc::{SvcCtx, calc::Calc},
    ud::UItemId,
};

#[derive(Copy, Clone)]
pub(crate) enum NEffectChargeMultGetter {
    AarRep,
}
impl NEffectChargeMultGetter {
    pub(crate) fn get(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        chargedness: UnitInterval,
    ) -> Option<PValue> {
        match self {
            Self::AarRep => get_aar_rep(ctx, calc, item_uid, chargedness),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter implementations
////////////////////////////////////////////////////////////////////////////////////////////////////
fn get_aar_rep(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, chargedness: UnitInterval) -> Option<PValue> {
    if let Some(charge_uid) = ctx.u_data.items.get(item_uid).get_charge_uid()
        && ctx.u_data.items.get(charge_uid).get_rendered_type_aid() == AItemId::NANITE_REPAIR_PASTE
        && let Some(rep_mult) = calc.get_item_oattr_l2o(ctx, item_uid, ctx.ac().charged_armor_dmg_mult)
    {
        return Some(
            PValue::from_finite_value_clamped(rep_mult - Value::ONE) * chargedness.into_pvalue() + PValue::ONE,
        );
    }
    None
}
