use crate::{
    PValue, Value,
    stats::StatRounding,
    svc::{
        Calc, SvcCtx, Vast,
        err::IntStatItemError,
        vast::stats::{
            item_checks::{check_drone, check_fighter, check_module_service, check_rig},
            resource::shared::get_rounded_val,
        },
    },
    ud::UItemId,
};

impl Vast {
    pub(in crate::svc) fn get_stat_item_cpu_use(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        rounding: StatRounding,
    ) -> Result<Value, IntStatItemError<!>> {
        check_module_service(ctx.u_data, item_uid)?;
        Ok(get_rounded_val(ctx, calc, item_uid, ctx.ac().cpu, rounding).unwrap_or(Value::ZERO))
    }
    pub(in crate::svc) fn get_stat_item_powergrid_use(
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        rounding: StatRounding,
    ) -> Result<Value, IntStatItemError<!>> {
        check_module_service(ctx.u_data, item_uid)?;
        Ok(get_rounded_val(ctx, calc, item_uid, ctx.ac().power, rounding).unwrap_or(Value::ZERO))
    }
    pub(in crate::svc) fn get_stat_item_calibration_use(
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<Value, IntStatItemError<!>> {
        let rig = check_rig(ctx.u_data, item_uid)?;
        Ok(rig.get_r_item_base().unwrap().calibration_use.unwrap_or(Value::ZERO))
    }
    pub(in crate::svc) fn get_stat_item_drone_bay_use(
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        let drone = check_drone(ctx.u_data, item_uid)?;
        Ok(drone.get_r_item_base().unwrap().volume)
    }
    pub(in crate::svc) fn get_stat_item_drone_bandwidth_use(
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<Value, IntStatItemError<!>> {
        let drone = check_drone(ctx.u_data, item_uid)?;
        Ok(drone
            .get_r_item_flex_data()
            .unwrap()
            .bandwidth_use
            .unwrap_or(Value::ZERO))
    }
    pub(in crate::svc) fn get_stat_item_fighter_bay_use(
        ctx: &SvcCtx,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        let fighter = check_fighter(ctx.u_data, item_uid)?;
        let count = fighter.get_count_info_effective().unwrap();
        Ok(fighter.get_r_item_base().unwrap().volume * count.current.into_pvalue())
    }
}
