use crate::{Count, OrderedPos, Value, sol::SolCore, ud::UFitId};

/// What a ship has for rigs and low slot modules, besides CPU and powergrid.
#[derive(Copy, Clone, PartialEq)]
pub(in crate::api::fit::opt_dmg) struct OptDmgHardLimits {
    calibration: Option<Value>,
    rig_slots: Option<Count>,
    low_slots: Option<Count>,
}

impl SolCore {
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_hard_limits(&mut self, fit_uid: UFitId) -> OptDmgHardLimits {
        let fit = self.u_data.fits.get(fit_uid);
        OptDmgHardLimits {
            calibration: self.svc.get_stat_fit_calibration(&self.u_data, fit_uid, fit).output,
            rig_slots: self.svc.get_stat_fit_rig_slots(&self.u_data, fit_uid, fit).total,
            low_slots: self.svc.get_stat_fit_low_slots(&self.u_data, fit_uid, fit).total,
        }
    }
    /// Get count of rig slots which can be used.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_rig_slot_count(&mut self, fit_uid: UFitId) -> usize {
        let fit = self.u_data.fits.get(fit_uid);
        let stat = self.svc.get_stat_fit_rig_slots(&self.u_data, fit_uid, fit);
        let total = stat.total.map_or(0, |total| total.into_u32());
        total.saturating_sub(stat.used_items.into_u32()) as usize
    }
    /// Get count of low slots which can be used.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_slot_count(&mut self, fit_uid: UFitId) -> usize {
        let fit = self.u_data.fits.get(fit_uid);
        let Some(total) = self.svc.get_stat_fit_low_slots(&self.u_data, fit_uid, fit).total else {
            return 0;
        };
        let total = total.into_u32() as usize;
        // Modules are added to first free positions, so gaps between fitted modules count as free,
        // and modules past the last slot take none. Slot stats cap total at the position count,
        // where every position is below it
        let fitted = match OrderedPos::from_usize_checked(total) {
            Ok(total_pos) => fit.mods_low.item_count_before(total_pos),
            Err(..) => fit.mods_low.item_count(),
        };
        total.saturating_sub(fitted)
    }
}
