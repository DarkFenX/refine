use crate::{
    Value,
    rd::{RAttrId, RState},
    stats::{StatFighterBay, StatResource, StatRounding},
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, shared::float_unerr_round, stats::resource::shared::get_rounded_val},
    },
    ud::{UFit, UItemId},
};

impl VastFitData {
    // Public methods
    pub(in crate::svc) fn get_stat_cpu(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
        rounding: StatRounding,
    ) -> StatResource {
        get_resource_stats_fitting(
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
            rounding,
        )
    }
    pub(in crate::svc) fn get_stat_powergrid(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
        rounding: StatRounding,
    ) -> StatResource {
        get_resource_stats_fitting(
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
            rounding,
        )
    }
    pub(in crate::svc) fn get_stat_calibration(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatResource {
        get_resource_stats_other(
            ctx,
            calc,
            fit,
            self.rigs_calibration.values().copied(),
            ctx.ac().upgrade_capacity,
        )
    }
    pub(in crate::svc) fn get_stat_drone_bay(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatResource {
        get_resource_stats_other(
            ctx,
            calc,
            fit,
            self.drones_volume.values().map(|v| v.into_value()),
            ctx.ac().drone_capacity,
        )
    }
    pub(in crate::svc) fn get_stat_drone_bandwidth(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatResource {
        get_resource_stats_other(
            ctx,
            calc,
            fit,
            self.drones_online_bandwidth.values().copied(),
            ctx.ac().drone_bandwidth,
        )
    }
    pub(in crate::svc) fn get_stat_fighter_bay(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatFighterBay {
        let output = calc.get_oitem_oattr_afb_ol2(ctx, fit.ship, ctx.ac().ftr_capacity, Value::ZERO);
        let mut used_inbay = Value::ZERO;
        let mut used_all = Value::ZERO;
        for (&fighter_uid, volume) in self.fighters_volume.iter() {
            let volume = volume.into_value();
            used_all += volume;
            // Reading item state is cheaper than checking presence in fighters_online
            if ctx.u_data.items.get(fighter_uid).get_state() < RState::Online {
                used_inbay += volume;
            }
        }
        StatFighterBay {
            used_inbay,
            used_all,
            output,
        }
    }
}

fn get_resource_stats_fitting(
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items: impl Iterator<Item = UItemId>,
    use_attr_rid: Option<RAttrId>,
    output_attr_rid: Option<RAttrId>,
    rounding: StatRounding,
) -> StatResource {
    let output = fit
        .ship
        .and_then(|ship_uid| get_rounded_val(ctx, calc, ship_uid, output_attr_rid, rounding));
    let used = items
        .filter_map(|item_uid| get_rounded_val(ctx, calc, item_uid, use_attr_rid, rounding))
        .sum();
    StatResource {
        used: float_unerr_round(ctx, use_attr_rid, used),
        output,
    }
}
fn get_resource_stats_other(
    ctx: &SvcCtx,
    calc: &mut Calc,
    fit: &UFit,
    items_use: impl Iterator<Item = Value>,
    output_attr_rid: Option<RAttrId>,
) -> StatResource {
    let output = calc.get_oitem_oattr_afb_ol2(ctx, fit.ship, output_attr_rid, Value::ZERO);
    let used = items_use.sum();
    StatResource { used, output }
}
