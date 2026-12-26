use crate::{
    PValue, Value,
    nd::{NEffectOutputGetter, NEffectProjOpcSpec},
    rd::{RAttrConsts, RAttrId, REffect},
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView},
        funcs,
        output::{Output, OutputSimple},
    },
    ud::{UItem, UItemId},
};

pub(crate) struct NEffectEcm {
    pub(crate) checker: Option<NEffectEcmChecker>,
    pub(crate) ospec: NEffectProjOpcSpec<NEffectEcmOutputGetter>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Base item checker
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) enum NEffectEcmChecker {
    Bomb,
}
impl NEffectEcmChecker {
    pub(crate) fn check(self, u_item: &UItem, attr_consts: &RAttrConsts) -> bool {
        match self {
            Self::Bomb => check_bomb(u_item, attr_consts),
        }
    }
}

fn check_bomb(u_item: &UItem, attr_consts: &RAttrConsts) -> bool {
    let Some(rifd) = u_item.get_r_item_flex_data() else {
        return false;
    };
    rifd.get_oattr_ffb(attr_consts.scan_radar_strength_bonus, Value::ZERO) > Value::ZERO
        || rifd.get_oattr_ffb(attr_consts.scan_magnetometric_strength_bonus, Value::ZERO) > Value::ZERO
        || rifd.get_oattr_ffb(attr_consts.scan_gravimetric_strength_bonus, Value::ZERO) > Value::ZERO
        || rifd.get_oattr_ffb(attr_consts.scan_ladar_strength_bonus, Value::ZERO) > Value::ZERO
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Output amount
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) struct NEffectEcmAmount {
    pub(crate) radar: PValue,
    pub(crate) magnetometric: PValue,
    pub(crate) gravimetric: PValue,
    pub(crate) ladar: PValue,
    pub(crate) duration: PValue,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Getter
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) enum NEffectEcmOutputGetter {
    Direct,
    Burst,
    Aoe,
    Bomb,
    Entity,
    FtrAbil,
}
impl NEffectOutputGetter for NEffectEcmOutputGetter {
    type Instance = NEffectEcmAmount;
    type XArgs = ();

    fn get<V>(
        self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        view: V,
        effect: &REffect,
        _xargs: Self::XArgs,
    ) -> Option<Output<Self::Instance>>
    where
        V: CalcItemView,
    {
        let item_uid = view.expect_regular();
        match self {
            Self::Direct => get_direct(ctx, calc, item_uid, effect),
            Self::Burst => get_burst(ctx, calc, item_uid),
            Self::Aoe => get_aoe(ctx, calc, item_uid),
            Self::Bomb => get_bomb(ctx, calc, item_uid),
            Self::Entity => get_entity(ctx, calc, item_uid),
            Self::FtrAbil => get_ftr_abil(ctx, calc, item_uid, effect),
        }
    }
}

fn get_direct(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, effect: &REffect) -> Option<Output<NEffectEcmAmount>> {
    let (radar, magnetometric, gravimetric, ladar) = get_std_ecm_values(ctx, calc, item_uid)?;
    let duration = funcs::get_effect_duration_s(ctx, calc, item_uid, effect)?;
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration,
        },
        delay: PValue::ZERO,
    }))
}

fn get_burst(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<NEffectEcmAmount>> {
    let (radar, magnetometric, gravimetric, ladar) = get_std_ecm_values(ctx, calc, item_uid)?;
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration: PValue::ZERO,
        },
        delay: PValue::ZERO,
    }))
}

fn get_aoe(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<NEffectEcmAmount>> {
    let (radar, magnetometric, gravimetric, ladar) = get_std_ecm_values(ctx, calc, item_uid)?;
    let duration = PValue::from_finite_value_clamped(
        calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().doomsday_aoe_duration, Value::ZERO) / Value::THOUSAND,
    );
    let delay = PValue::from_finite_value_clamped(
        calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().doomsday_warning_duration, Value::ZERO) / Value::THOUSAND,
    );
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration,
        },
        delay,
    }))
}

fn get_bomb(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<NEffectEcmAmount>> {
    let (mut radar, mut magnetometric, mut gravimetric, mut ladar) = get_std_ecm_values(ctx, calc, item_uid)?;
    // Do not return ECM stats for non-ecm bombs
    if radar <= PValue::ZERO && magnetometric <= PValue::ZERO && gravimetric <= PValue::ZERO && ladar <= PValue::ZERO {
        return None;
    }
    if let Some(mult) = ctx.u_data.get_charge_mult(item_uid) {
        radar *= mult;
        magnetometric *= mult;
        gravimetric *= mult;
        ladar *= mult;
    }
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration: PValue::ZERO,
        },
        delay: PValue::ZERO,
    }))
}

fn get_entity(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<Output<NEffectEcmAmount>> {
    let (radar, magnetometric, gravimetric, ladar) = get_std_ecm_values(ctx, calc, item_uid)?;
    let duration = PValue::from_finite_value_clamped(
        calc.get_item_oattr_ffb_l2(ctx, item_uid, ctx.ac().ecm_jam_duration, Value::ZERO) / Value::THOUSAND,
    );
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration,
        },
        delay: PValue::ZERO,
    }))
}

fn get_ftr_abil(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    effect: &REffect,
) -> Option<Output<NEffectEcmAmount>> {
    let (mut radar, mut magnetometric, mut gravimetric, mut ladar) = get_ecm_values(
        ctx,
        calc,
        item_uid,
        ctx.ac().ftr_abil_ecm_strength_radar,
        ctx.ac().ftr_abil_ecm_strength_magnetometric,
        ctx.ac().ftr_abil_ecm_strength_gravimetric,
        ctx.ac().ftr_abil_ecm_strength_ladar,
    )?;
    let duration = funcs::get_effect_duration_s(ctx, calc, item_uid, effect)?;
    if let Ok(u_fighter) = ctx.u_data.items.get(item_uid).dc_fighter()
        && let Some(count) = u_fighter.get_count_effective()
    {
        let str_mult = count.into_pvalue();
        radar *= str_mult;
        magnetometric *= str_mult;
        gravimetric *= str_mult;
        ladar *= str_mult;
    }
    Some(Output::Simple(OutputSimple {
        instance: NEffectEcmAmount {
            radar,
            magnetometric,
            gravimetric,
            ladar,
            duration,
        },
        delay: PValue::ZERO,
    }))
}

fn get_std_ecm_values(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId) -> Option<(PValue, PValue, PValue, PValue)> {
    get_ecm_values(
        ctx,
        calc,
        item_uid,
        ctx.ac().scan_radar_strength_bonus,
        ctx.ac().scan_magnetometric_strength_bonus,
        ctx.ac().scan_gravimetric_strength_bonus,
        ctx.ac().scan_ladar_strength_bonus,
    )
}

fn get_ecm_values(
    ctx: &SvcCtx,
    calc: &mut Calc,
    item_uid: UItemId,
    radar_attr_rid: Option<RAttrId>,
    magnetometric_attr_rid: Option<RAttrId>,
    gravimetric_attr_rid: Option<RAttrId>,
    ladar_attr_rid: Option<RAttrId>,
) -> Option<(PValue, PValue, PValue, PValue)> {
    Some((
        PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(ctx, item_uid, radar_attr_rid, Value::ZERO)),
        PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(
            ctx,
            item_uid,
            magnetometric_attr_rid,
            Value::ZERO,
        )),
        PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(ctx, item_uid, gravimetric_attr_rid, Value::ZERO)),
        PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_l2(ctx, item_uid, ladar_attr_rid, Value::ZERO)),
    ))
}
