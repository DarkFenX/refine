use crate::{
    PValue, Value,
    sol::SolCore,
    stats::{StatResource, StatRounding},
    ud::UFitId,
};

// Resource use is rounded to 2 digits by stats
pub(in crate::api::fit::opt_dmg) const FITTING_TOLERANCE: PValue = PValue::from_finite_f64_clamped(0.02);

/// Amount of CPU and powergrid. If it is what a fit has left, it is negative when the fit takes too
/// much.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgFitting {
    pub(in crate::api::fit::opt_dmg) cpu: Value,
    pub(in crate::api::fit::opt_dmg) powergrid: Value,
}
impl OptDmgFitting {
    pub(in crate::api::fit::opt_dmg) fn is_enough(&self) -> bool {
        self.cpu >= Value::ZERO && self.powergrid >= Value::ZERO
    }
}

impl SolCore {
    /// Get CPU and powergrid which are not used.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_fitting(&mut self, fit_uid: UFitId) -> OptDmgFitting {
        let fit = self.u_data.fits.get(fit_uid);
        let get_free = |stat: StatResource| stat.output.unwrap_or(Value::ZERO) - stat.used;
        OptDmgFitting {
            cpu: get_free(
                self.svc
                    .get_stat_fit_cpu(&self.u_data, fit_uid, fit, StatRounding::Optimistic),
            ),
            powergrid: get_free(
                self.svc
                    .get_stat_fit_powergrid(&self.u_data, fit_uid, fit, StatRounding::Optimistic),
            ),
        }
    }
}
