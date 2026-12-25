use crate::{
    PValue,
    api::fit::opt_dmg::stat_options::OptDmgStatOptions,
    sol::SolCore,
    stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions, StatTimeOptionsBurst, StatTimeOptionsSim},
    ud::UFitId,
};

/// Stat which is optimized.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgStat {
    item_kinds: StatDmgItemKinds,
    time_options: StatTimeOptions,
    // Over limited time, weapons make a whole number of shots, and small improvements can change
    // nothing on their own. Over unlimited time, reloads make faster weapons worth less. Burst
    // damage has neither, and what improves it improves damage over time as well
    smooth_time_options: StatTimeOptions,
    // Faster reloads do not change burst damage, and can add no whole shot over limited time
    endless_time_options: Option<StatTimeOptions>,
    crit_options: StatCritOptions,
}
impl OptDmgStat {
    pub(in crate::api::fit::opt_dmg) fn new(options: &OptDmgStatOptions) -> Self {
        Self {
            item_kinds: options.item_kinds,
            time_options: options.time_options,
            smooth_time_options: match options.time_options {
                StatTimeOptions::Sim(..) => StatTimeOptions::Burst(StatTimeOptionsBurst { .. }),
                burst => burst,
            },
            endless_time_options: match options.time_options {
                StatTimeOptions::Sim(sim) => Some(StatTimeOptions::Sim(StatTimeOptionsSim { time: None, ..sim })),
                _ => None,
            },
            crit_options: options.crit_options,
        }
    }
    /// Checks if damage is over some time, limited or not.
    pub(in crate::api::fit::opt_dmg) fn is_over_time(&self) -> bool {
        matches!(&self.time_options, StatTimeOptions::Sim(..))
    }
}

impl SolCore {
    /// Merged items have to be cleared by the caller if anything but attribute values was changed.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_stat(&mut self, fit_uid: UFitId, stat: &OptDmgStat) -> PValue {
        self.get_opt_dmg_stat_over_time(fit_uid, stat, stat.time_options)
    }
    /// The same, but it does not change in steps.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_smooth_stat(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
    ) -> PValue {
        self.get_opt_dmg_stat_over_time(fit_uid, stat, stat.smooth_time_options)
    }
    /// The same over unlimited time, if the stat is over some time.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_endless_stat(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
    ) -> Option<PValue> {
        Some(self.get_opt_dmg_stat_over_time(fit_uid, stat, stat.endless_time_options?))
    }
    fn get_opt_dmg_stat_over_time(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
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
                stat.item_kinds,
                time_options,
                stat.crit_options,
            )
            .dps;
        dps.em + dps.thermal + dps.kinetic + dps.explosive
    }
}
