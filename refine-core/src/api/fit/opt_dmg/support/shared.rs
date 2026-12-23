use crate::{PValue, api::fit::opt_dmg::plan::OptDmgPlan, sol::SolCore, ud::UFitId};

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
        self.reuse.cseq_cache.clear();
        match plan.projectee_uid {
            None => {
                let dps = self
                    .svc
                    .get_stat_fit_dmg_raw(
                        &mut self.reuse.cseq_cache,
                        &mut self.reuse.merged_items_cache,
                        &self.u_data,
                        fit_uid,
                        plan.item_kinds,
                        plan.time_options,
                        plan.crit_options,
                    )
                    .dps;
                dps.em + dps.thermal + dps.kinetic + dps.explosive
            }
            Some(projectee_uid) => {
                let dps = self
                    .svc
                    .get_stat_fit_dmg_applied(
                        &mut self.reuse.cseq_cache,
                        &mut self.reuse.merged_items_cache,
                        &self.u_data,
                        fit_uid,
                        plan.item_kinds,
                        plan.time_options,
                        plan.crit_options,
                        projectee_uid,
                    )
                    .dps;
                dps.em + dps.thermal + dps.kinetic + dps.explosive
            }
        }
    }
}
