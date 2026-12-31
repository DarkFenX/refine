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

/// Output and use of CPU or powergrid.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgResource {
    pub(in crate::api::fit::opt_dmg) output: Value,
    pub(in crate::api::fit::opt_dmg) used: Value,
}
impl OptDmgResource {
    pub(in crate::api::fit::opt_dmg) fn get_free(&self) -> Value {
        self.output - self.used
    }
}

/// Output and use of both resources.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct OptDmgResources {
    pub(in crate::api::fit::opt_dmg) cpu: OptDmgResource,
    pub(in crate::api::fit::opt_dmg) powergrid: OptDmgResource,
}
impl OptDmgResources {
    pub(in crate::api::fit::opt_dmg) fn get_free(&self) -> OptDmgFitting {
        OptDmgFitting {
            cpu: self.cpu.get_free(),
            powergrid: self.powergrid.get_free(),
        }
    }
}

impl SolCore {
    /// Get CPU and powergrid which are not used.
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_fitting(
        &mut self,
        fit_uid: UFitId,
        fitting_rounding: StatRounding,
    ) -> OptDmgFitting {
        self.get_opt_dmg_resources(fit_uid, fitting_rounding).get_free()
    }
    pub(in crate::api::fit::opt_dmg) fn get_opt_dmg_resources(
        &mut self,
        fit_uid: UFitId,
        fitting_rounding: StatRounding,
    ) -> OptDmgResources {
        let fit = self.u_data.fits.get(fit_uid);
        let make_resource = |stat: StatResource| OptDmgResource {
            output: stat.output.unwrap_or(Value::ZERO),
            used: stat.used,
        };
        OptDmgResources {
            cpu: make_resource(self.svc.get_stat_fit_cpu(&self.u_data, fit_uid, fit, fitting_rounding)),
            powergrid: make_resource(
                self.svc
                    .get_stat_fit_powergrid(&self.u_data, fit_uid, fit, fitting_rounding),
            ),
        }
    }
}
