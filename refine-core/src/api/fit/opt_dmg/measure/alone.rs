use crate::{
    PValue, Value,
    api::fit::opt_dmg::support::{FITTING_TOLERANCE, OptDmgFitting, OptDmgHardLimits, OptDmgItem, OptDmgStat},
    rd::{RAttrId, RState},
    sol::SolCore,
    stats::StatRounding,
    svc::calc::CalcAffectorAttr,
    ud::{UFitId, UItem, UItemId},
};

/// What the fit has without measured candidates.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgBase {
    pub(in crate::api::fit::opt_dmg) dps: PValue,
    pub(in crate::api::fit::opt_dmg) smooth_dps: PValue,
    pub(in crate::api::fit::opt_dmg) endless_dps: Option<PValue>,
    pub(in crate::api::fit::opt_dmg) fitting: OptDmgFitting,
    pub(in crate::api::fit::opt_dmg) hard_limits: OptDmgHardLimits,
}

/// Candidate which can be fitted.
pub(in crate::api::fit::opt_dmg) struct OptDmgCandidate {
    pub(in crate::api::fit::opt_dmg) item: OptDmgItem,
    /// Position of its type. For mutated candidates, it is the type after mutation.
    pub(in crate::api::fit::opt_dmg) type_index: usize,
    /// Whether it can be added to the fit without changing limits on count.
    pub(in crate::api::fit::opt_dmg) is_within_count_limits: bool,
    pub(in crate::api::fit::opt_dmg) alone: OptDmgAlone,
}

/// What a candidate does when there are no other ones, except for fixed ones in some cases.
#[derive(Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgAlone {
    // Smooth one
    pub(in crate::api::fit::opt_dmg) dps: PValue,
    // Whether it improves the stat, but not the smooth one
    pub(super) has_hidden_gain: bool,
    // CPU and powergrid it takes
    pub(in crate::api::fit::opt_dmg) taken: OptDmgFitting,
    // How much more of them there is, besides what it takes
    given: OptDmgFitting,
    // Values of attributes the type affects something with, in the same order
    pub(in crate::api::fit::opt_dmg) values: Vec<Value>,
}

impl OptDmgAlone {
    pub(in crate::api::fit::opt_dmg) fn raises_damage(&self, base: &OptDmgBase) -> bool {
        self.dps > base.smooth_dps || self.has_hidden_gain
    }
    pub(super) fn gives_fitting(&self) -> bool {
        let tolerance = FITTING_TOLERANCE.into_value();
        self.given.cpu > tolerance || self.given.powergrid > tolerance
    }
    pub(super) fn changes_fitting(&self) -> bool {
        self.given.cpu.abs() > FITTING_TOLERANCE || self.given.powergrid.abs() > FITTING_TOLERANCE
    }
    /// Checks if it does something the search does not support.
    pub(in crate::api::fit::opt_dmg) fn is_unusual(&self) -> bool {
        self.has_hidden_gain || self.changes_fitting()
    }
}

impl SolCore {
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_base(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        fitting_rounding: StatRounding,
    ) -> OptDmgBase {
        self.reuse.merged_items_cache.clear();
        OptDmgBase {
            dps: self.get_opt_dmg_stat(fit_uid, stat),
            smooth_dps: self.get_opt_dmg_smooth_stat(fit_uid, stat),
            endless_dps: self.get_opt_dmg_endless_stat(fit_uid, stat),
            fitting: self.get_opt_dmg_fitting(fit_uid, fitting_rounding),
            hard_limits: self.get_opt_dmg_hard_limits(fit_uid),
        }
    }
    /// Only the measured item should be added to the fit.
    pub(in crate::api::fit::opt_dmg) fn measure_opt_dmg_alone(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        fitting_rounding: StatRounding,
        base: &OptDmgBase,
        type_attrs: &[CalcAffectorAttr],
        item_uid: UItemId,
    ) -> OptDmgAlone {
        let dps = self.get_opt_dmg_smooth_stat(fit_uid, stat);
        let taken = self.get_opt_dmg_item_use(item_uid, fitting_rounding);
        let fitting = self.get_opt_dmg_fitting(fit_uid, fitting_rounding);
        OptDmgAlone {
            dps,
            has_hidden_gain: dps <= base.smooth_dps
                && stat.is_over_time()
                && (self.get_opt_dmg_stat(fit_uid, stat) > base.dps
                    || self.get_opt_dmg_endless_stat(fit_uid, stat) > base.endless_dps),
            given: OptDmgFitting {
                cpu: fitting.cpu + taken.cpu - base.fitting.cpu,
                powergrid: fitting.powergrid + taken.powergrid - base.fitting.powergrid,
            },
            taken,
            values: (type_attrs.iter())
                .map(|attr| self.get_opt_dmg_attr_value(item_uid, attr.attr_rid))
                .collect(),
        }
    }
    /// Get CPU and powergrid an item takes.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_item_use(
        &mut self,
        item_uid: UItemId,
        fitting_rounding: StatRounding,
    ) -> OptDmgFitting {
        // Rigs do not take any
        let is_user = match self.u_data.items.get(item_uid) {
            UItem::Module(module) => module.get_state() >= RState::Online,
            _ => false,
        };
        if !is_user {
            return OptDmgFitting {
                cpu: Value::ZERO,
                powergrid: Value::ZERO,
            };
        }
        let cpu = self.svc.get_stat_item_cpu_use(&self.u_data, item_uid, fitting_rounding);
        let powergrid = self
            .svc
            .get_stat_item_powergrid_use(&self.u_data, item_uid, fitting_rounding);
        OptDmgFitting {
            cpu: cpu.unwrap_or(Value::ZERO),
            powergrid: powergrid.unwrap_or(Value::ZERO),
        }
    }
    /// Get items which change passed attributes of an item.
    pub(super) fn get_opt_dmg_affectors(
        &mut self,
        item_uid: UItemId,
        attr_rids: impl Iterator<Item = RAttrId>,
    ) -> Vec<UItemId> {
        attr_rids
            .flat_map(|attr_rid| self.svc.get_item_attr_affector_uids(&self.u_data, item_uid, attr_rid))
            .collect()
    }
    /// Get items which change how much CPU and powergrid an item takes.
    pub(super) fn get_opt_dmg_use_affectors(&mut self, item_uid: UItemId) -> Vec<UItemId> {
        let attr_rids = self.iter_opt_dmg_use_attrs();
        self.get_opt_dmg_affectors(item_uid, attr_rids)
    }
    /// Get attributes for CPU and powergrid use of an item, and their values.
    pub(super) fn get_opt_dmg_use_values(&mut self, item_uid: UItemId) -> Vec<(RAttrId, Value)> {
        (self.iter_opt_dmg_use_attrs())
            .map(|attr_rid| (attr_rid, self.get_opt_dmg_attr_value(item_uid, attr_rid)))
            .collect()
    }
    fn iter_opt_dmg_use_attrs(&self) -> impl Iterator<Item = RAttrId> + use<> {
        let attr_consts = self.u_data.get_rd().get_attr_consts();
        [attr_consts.cpu, attr_consts.power].into_iter().flatten()
    }
    /// Get items which change how many items of the same group there can be.
    pub(super) fn get_opt_dmg_count_limit_affectors(&mut self, item_uid: UItemId) -> Vec<UItemId> {
        let attr_consts = self.u_data.get_rd().get_attr_consts();
        let attr_rids = [attr_consts.max_group_fitted, attr_consts.max_group_online];
        self.get_opt_dmg_affectors(item_uid, attr_rids.into_iter().flatten())
    }
    /// Get value which modifiers use.
    pub(super) fn get_opt_dmg_attr_value(&mut self, item_uid: UItemId, attr_rid: RAttrId) -> Value {
        self.svc
            .get_item_attr_val_full(&self.u_data, item_uid, attr_rid)
            .map_or(Value::ZERO, |cval| cval.modified_l1)
    }
}
