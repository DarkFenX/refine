use crate::{
    Count, OrderedPos,
    stats::{StatSlotOrdered, StatSlotUnordered},
    svc::{
        Calc, SvcCtx,
        vast::{VastFitData, shared::get_attr_as_count},
    },
    ud::UFit,
};

impl VastFitData {
    // Modules
    pub(in crate::svc) fn get_stat_high_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotOrdered {
        let used_items = Count::from_usize_clamped(fit.mods_high.item_count());
        let used_max = Count::from_usize_clamped(fit.mods_high.slot_count());
        let total = cap_ordered_total(get_attr_as_count(ctx, calc, fit.ship, ctx.ac().hi_slots));
        StatSlotOrdered {
            used_items,
            used_max,
            total,
        }
    }
    pub(in crate::svc) fn get_stat_mid_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotOrdered {
        let used_items = Count::from_usize_clamped(fit.mods_mid.item_count());
        let used_max = Count::from_usize_clamped(fit.mods_mid.slot_count());
        let total = cap_ordered_total(get_attr_as_count(ctx, calc, fit.ship, ctx.ac().med_slots));
        StatSlotOrdered {
            used_items,
            used_max,
            total,
        }
    }
    pub(in crate::svc) fn get_stat_low_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotOrdered {
        let used_items = Count::from_usize_clamped(fit.mods_low.item_count());
        let used_max = Count::from_usize_clamped(fit.mods_low.slot_count());
        let total = cap_ordered_total(get_attr_as_count(ctx, calc, fit.ship, ctx.ac().low_slots));
        StatSlotOrdered {
            used_items,
            used_max,
            total,
        }
    }
    pub(in crate::svc) fn get_stat_turret_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.mods_turret.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().turret_slots_left);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launcher_slots(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.mods_launcher.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().launcher_slots_left);
        StatSlotUnordered { used, total }
    }
    // Rigs
    pub(in crate::svc) fn get_stat_rig_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotOrdered {
        let used_items = Count::from_usize_clamped(fit.rigs.item_count());
        let used_max = Count::from_usize_clamped(fit.rigs.slot_count());
        let total = cap_ordered_total(get_attr_as_count(ctx, calc, fit.ship, ctx.ac().upgrade_slots_left));
        StatSlotOrdered {
            used_items,
            used_max,
            total,
        }
    }
    // Service
    pub(in crate::svc) fn get_stat_service_slots(&self, ctx: &SvcCtx, calc: &mut Calc, fit: &UFit) -> StatSlotOrdered {
        let used_items = Count::from_usize_clamped(fit.services.item_count());
        let used_max = Count::from_usize_clamped(fit.services.slot_count());
        let total = cap_ordered_total(get_attr_as_count(ctx, calc, fit.ship, ctx.ac().service_slots));
        StatSlotOrdered {
            used_items,
            used_max,
            total,
        }
    }
    // Subsystems
    pub(in crate::svc) fn get_stat_subsystem_slots(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(fit.subsystems.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().max_subsystems);
        StatSlotUnordered { used, total }
    }
    // Drones
    pub(in crate::svc) fn get_stat_launched_drones(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = self.get_launched_drone_count();
        let total = get_attr_as_count(ctx, calc, fit.character, ctx.ac().max_active_drones);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc::vast) fn get_launched_drone_count(&self) -> Count {
        Count::from_usize_clamped(self.drones_online_bandwidth.len())
    }
    // Fighters
    pub(in crate::svc) fn get_stat_launched_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_tubes);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc::vast::stats) fn get_launched_fighter_count(&self) -> Count {
        Count::from_usize_clamped(self.fighters_online.len())
    }
    pub(in crate::svc) fn get_stat_launched_heavy_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.heavy_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_heavy_slots);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launched_light_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.light_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_light_slots);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launched_support_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.support_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_support_slots);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launched_st_heavy_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.st_heavy_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_st_heavy_slots);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launched_st_light_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.st_light_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_st_light_slots);
        StatSlotUnordered { used, total }
    }
    pub(in crate::svc) fn get_stat_launched_st_support_fighters(
        &self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> StatSlotUnordered {
        let used = Count::from_usize_clamped(self.st_support_fighters_online.len());
        let total = get_attr_as_count(ctx, calc, fit.ship, ctx.ac().ftr_st_support_slots);
        StatSlotUnordered { used, total }
    }
}

// Ordered items can't take positions past the last one, so there can't be more slots than positions
fn cap_ordered_total(total: Option<Count>) -> Option<Count> {
    total.map(|total| total.min(Count::from_usize_clamped(OrderedPos::MAX.into_usize() + 1)))
}
