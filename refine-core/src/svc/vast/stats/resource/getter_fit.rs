use crate::{
    Value,
    rd::{RAttrId, RState},
    stats::{StatFighterBay, StatResource},
    svc::{Calc, SvcCtx, vast::VastFitData},
    ud::{UFit, UItemId},
};

impl VastFitData {
    // Public methods
    pub(in crate::svc) fn get_stat_cpu(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatResource {
        get_resource_stats_fitting(
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().cpu,
            ctx.ac().cpu_output,
        )
    }
    pub(in crate::svc) fn get_stat_powergrid(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatResource {
        get_resource_stats_fitting(
            ctx,
            calc,
            fit,
            self.mods_svcs_online.iter().copied(),
            ctx.ac().power,
            ctx.ac().power_output,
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
) -> StatResource {
    let output = calc.get_oitem_oattr_afb_ol2(ctx, fit.ship, output_attr_rid, Value::ZERO);
    let used: Value = items
        .filter_map(|item_uid| calc.get_item_oattr_ol2(ctx, item_uid, use_attr_rid))
        .sum();
    let used = match use_attr_rid {
        Some(use_attr_rid) => ctx
            .u_data
            .get_rd()
            .get_attr_by_rid(use_attr_rid)
            .float_unerr_round(used),
        None => used,
    };
    StatResource { used, output }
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
