use crate::{
    PValue, Value,
    rd::{RAttrId, REffect},
    svc::{
        SvcCtx,
        calc::{Calc, CalcItemView},
        funcs,
    },
    ud::{UItemId, UProjData},
    util::Xyz,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::nd::effect::specs::proj_mult_getter) fn get_std_missile_application_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    projectee_uid: UItemId,
    proj_data: UProjData,
) -> PValue
where
    V: CalcItemView,
{
    let src_drf = PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(
        ctx,
        calc,
        ctx.ac().aoe_dmg_reduction_factor,
        Value::ZERO,
    ));
    get_missile_application_mult(
        ctx,
        calc,
        projector,
        projectee_uid,
        proj_data,
        ctx.ac().aoe_cloud_size,
        ctx.ac().aoe_velocity,
        src_drf,
    )
}
pub(super) fn get_legacy_missile_application_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    projectee_uid: UItemId,
    proj_data: UProjData,
    src_er_attr_rid: Option<RAttrId>,
    src_ev_attr_rid: Option<RAttrId>,
    src_drf_attr_rid: Option<RAttrId>,
    src_drs_attr_rid: Option<RAttrId>,
) -> PValue
where
    V: CalcItemView,
{
    // DRF is aggregated into a single attribute only for missiles; for effects where it hasn't been
    // adjusted (e.g. fighters), it still has to be calculated
    let src_drf = projector.get_oattr_ffb_l2(ctx, calc, src_drf_attr_rid, Value::ZERO);
    let src_drs = projector.get_oattr_ffb_l2(ctx, calc, src_drs_attr_rid, Value::ZERO);
    let src_drf = src_drf.log(src_drs);
    let src_drf = match src_drf.is_finite() {
        true => PValue::from_finite_value_clamped(src_drf),
        // Assume DRF of 0 in case of any unexpected values
        false => PValue::ZERO,
    };
    get_missile_application_mult(
        ctx,
        calc,
        projector,
        projectee_uid,
        proj_data,
        src_er_attr_rid,
        src_ev_attr_rid,
        src_drf,
    )
}
fn get_missile_application_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    projectee_uid: UItemId,
    proj_data: UProjData,
    src_er_attr_rid: Option<RAttrId>,
    src_ev_attr_rid: Option<RAttrId>,
    src_drf: PValue,
) -> PValue
where
    V: CalcItemView,
{
    let src_er = PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(ctx, calc, src_er_attr_rid, Value::ZERO));
    let src_ev = PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(ctx, calc, src_ev_attr_rid, Value::ZERO));
    let tgt_sig_radius = funcs::get_sig_radius(ctx, calc, projectee_uid);
    let tgt_speed = proj_data.get_tgt_speed() * funcs::get_speed(ctx, calc, projectee_uid);
    // "Static" part
    let radius_ratio = tgt_sig_radius / src_er;
    if radius_ratio.is_nan() {
        return PValue::ZERO;
    }
    // "Mobile" part
    let mobile_base = radius_ratio * src_ev / tgt_speed;
    // Mobile base >= 1 + positive DRF means that static part will always win, so return it early
    if !mobile_base.is_nan() && mobile_base >= PValue::ONE {
        return radius_ratio.clamp(PValue::ZERO, PValue::ONE);
    }
    let mobile_mult = mobile_base.pow_pvalue(src_drf);
    if mobile_mult.is_nan() {
        return PValue::ZERO;
    }
    radius_ratio.min(mobile_mult).clamp(PValue::ZERO, PValue::ONE)
}

pub(in crate::nd::effect::specs::proj_mult_getter) fn get_bomb_application_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    projectee_uid: UItemId,
) -> PValue
where
    V: CalcItemView,
{
    get_radius_ratio_mult(ctx, calc, projector, projectee_uid, ctx.ac().aoe_cloud_size)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) fn get_turret_application_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    effect: &REffect,
    projectee_uid: UItemId,
    proj_data: UProjData,
) -> PValue
where
    V: CalcItemView,
{
    let angular_speed = calc_angular(ctx, calc, projector, projectee_uid, proj_data);
    let turret_sig_radius = PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(
        ctx,
        calc,
        ctx.ac().optimal_sig_radius,
        Value::ZERO,
    ));
    let turret_tracking_speed =
        PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(ctx, calc, effect.track_attr_rid, Value::ZERO));
    let tgt_sig_radius = funcs::get_sig_radius(ctx, calc, projectee_uid);
    let exponent = (angular_speed * turret_sig_radius / (turret_tracking_speed * tgt_sig_radius)).powi(2);
    let result = (-exponent).exp2();
    match result.is_nan() {
        true => PValue::ZERO,
        false => result,
    }
}

pub(super) fn get_radius_ratio_mult<V>(
    ctx: &SvcCtx,
    calc: &mut Calc,
    projector: V,
    projectee_uid: UItemId,
    effect_radius_rid: Option<RAttrId>,
) -> PValue
where
    V: CalcItemView,
{
    let src_effect_radius =
        PValue::from_finite_value_clamped(projector.get_oattr_ffb_l2(ctx, calc, effect_radius_rid, Value::ZERO));
    let tgt_sig_radius = funcs::get_sig_radius(ctx, calc, projectee_uid);
    let radius_ratio = tgt_sig_radius / src_effect_radius;
    if radius_ratio.is_nan() {
        return PValue::ZERO;
    }
    radius_ratio.clamp(PValue::ZERO, PValue::ONE)
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Utility
////////////////////////////////////////////////////////////////////////////////////////////////////
fn calc_angular<V>(ctx: &SvcCtx, calc: &mut Calc, projector: V, projectee_uid: UItemId, proj_data: UProjData) -> PValue
where
    V: CalcItemView,
{
    let coordinates = proj_data.get_tgt_coordinates() - proj_data.get_src_coordinates();
    let src_velocity = match ctx.u_data.get_physics_carrier(projector.get_item_uid()) {
        Some(projector_carrier_key) => get_vector(
            ctx,
            calc,
            projector_carrier_key,
            proj_data.get_src_direction(),
            proj_data.get_src_speed(),
        ),
        None => Xyz::default(),
    };
    let tgt_velocity = get_vector(
        ctx,
        calc,
        projectee_uid,
        proj_data.get_tgt_direction(),
        proj_data.get_tgt_speed(),
    );
    let velocity = tgt_velocity - src_velocity;
    let range_c2c = proj_data.get_range_c2c();
    let result = Xyz::get_vector_cross_product(velocity, coordinates).get_vector_magnitude() / range_c2c.powi(2);
    match result.is_nan() {
        true => PValue::ZERO,
        false => result,
    }
}

fn get_vector(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, direction: Xyz, speed_perc: PValue) -> Xyz {
    if speed_perc <= PValue::ZERO {
        return Xyz::default();
    }
    let speed_max = funcs::get_speed(ctx, calc, item_uid);
    if speed_max <= PValue::ZERO {
        return Xyz::default();
    }
    direction * (speed_perc * speed_max)
}
