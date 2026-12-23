use crate::{PValue, api::fit::opt_dmg::plan::OptDmgPlan, sol::SolCore, stats::StatTimeOptions, ud::UFitId};

impl SolCore {
    /// Run the closure with transaction recording paused, restoring the item ID counter after.
    ///
    /// The closure must leave the solar system as it was.
    pub(in crate::api::fit::opt_dmg) fn internal_with_unrecorded_changes<R>(
        &mut self,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let savepoint = self.internal_tx_savepoint();
        self.undo.pause();
        let item_id_counter = self.u_data.items.get_id_counter();
        let result = f(self);
        self.u_data.items.set_id_counter(item_id_counter);
        self.undo.close(savepoint);
        result
    }
    /// Merged items have to be cleared by the caller if anything but attribute values was changed.
    pub(in crate::api::fit::opt_dmg) fn internal_get_opt_dmg_stat(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
    ) -> PValue {
        self.get_opt_dmg_stat_over_time(fit_uid, plan, plan.time_options)
    }
    /// The same, but it does not change in steps.
    pub(in crate::api::fit::opt_dmg) fn internal_get_opt_dmg_smooth_stat(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
    ) -> PValue {
        self.get_opt_dmg_stat_over_time(fit_uid, plan, plan.smooth_time_options)
    }
    fn get_opt_dmg_stat_over_time(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        time_options: StatTimeOptions,
    ) -> PValue {
        self.reuse.cseq_cache.clear();
        let dps = self
            .svc
            .get_stat_fit_dmg_raw(
                &mut self.reuse.cseq_cache,
                &mut self.reuse.merged_items_cache,
                &self.u_data,
                fit_uid,
                plan.item_kinds,
                time_options,
                plan.crit_options,
            )
            .dps;
        dps.em + dps.thermal + dps.kinetic + dps.explosive
    }
}
