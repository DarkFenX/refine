use crate::{
    PValue, Value,
    api::fit::opt_dmg::support::{FITTING_TOLERANCE, OptDmgFitting, OptDmgResource, OptDmgResources},
};

/// Item which gives CPU or powergrid, and what the fit has with one such item added to a set.
pub(super) struct FittingOption {
    pub(super) index: usize,
    pub(super) is_rig: bool,
    pub(super) resources: OptDmgResources,
    /// CPU and powergrid it takes itself.
    pub(super) own_use: OptDmgFitting,
}

/// The most CPU and powergrid there can be after several items are added.
///
/// Sets and items which can't be fitted, whatever is added to them, are skipped because of it. The
/// estimate can be too high, but never too low.
pub(super) struct Reach {
    cpu: Option<ResourceReach>,
    powergrid: Option<ResourceReach>,
}
impl Reach {
    /// It is not known what can be reached.
    pub(super) fn new_unknown() -> Self {
        Self {
            cpu: None,
            powergrid: None,
        }
    }
    pub(super) fn new(set: &OptDmgResources, options: &[FittingOption]) -> Self {
        Self {
            cpu: ResourceReach::try_new(set.cpu, options, |option| (option.resources.cpu, option.own_use.cpu)),
            powergrid: ResourceReach::try_new(set.powergrid, options, |option| {
                (option.resources.powergrid, option.own_use.powergrid)
            }),
        }
    }
    /// Checks if there can be enough of both after more items are added to what is fitted.
    pub(super) fn can_be_enough(&self, fitted: &OptDmgResources, rig_count: usize, module_count: usize) -> bool {
        let is_reachable = |reach: &Option<ResourceReach>, fitted: OptDmgResource| match reach {
            Some(reach) => reach.get_highest_free(fitted, rig_count, module_count) >= -FITTING_TOLERANCE,
            None => true,
        };
        is_reachable(&self.cpu, fitted.cpu) && is_reachable(&self.powergrid, fitted.powergrid)
    }
}

struct ResourceReach {
    rig: BestChanges,
    module: BestChanges,
}
impl ResourceReach {
    // Returns nothing if it is not known how much there can be. If items lower output, or raise use
    // which other ones lower, then what an item gives can be higher when there are other ones
    fn try_new(
        set: OptDmgResource,
        options: &[FittingOption],
        get_values: fn(&FittingOption) -> (OptDmgResource, Value),
    ) -> Option<Self> {
        let mut reach = Self {
            rig: BestChanges::new(),
            module: BestChanges::new(),
        };
        let tolerance = FITTING_TOLERANCE.into_value();
        let mut is_use_raised = false;
        let mut is_use_lowered = false;
        for option in options {
            let (resource, own_use) = get_values(option);
            let output_change = resource.output - set.output;
            let use_change = resource.used - own_use - set.used;
            if output_change < -tolerance {
                return None;
            }
            is_use_raised |= use_change > tolerance;
            is_use_lowered |= use_change < -tolerance;
            let best = match option.is_rig {
                true => &mut reach.rig,
                false => &mut reach.module,
            };
            if output_change > tolerance {
                // Values are rounded, so the real ratio can be a bit higher
                let output = PValue::from_finite_value_clamped(set.output - tolerance);
                if output == PValue::ZERO {
                    return None;
                }
                let ratio = PValue::from_finite_value_clamped(resource.output + tolerance) / output;
                best.output_mult = best.output_mult.max(ratio);
            }
            let given = -use_change - own_use + tolerance;
            best.given = best.given.max(PValue::from_finite_value_clamped(given));
        }
        (!is_use_raised || !is_use_lowered).then_some(reach)
    }
    fn get_highest_free(&self, fitted: OptDmgResource, rig_count: usize, module_count: usize) -> Value {
        // Bonuses to output multiply each other. If some are added instead, it is less than that.
        // Items which lower the same use do less together than separately
        let output_mult =
            self.rig.output_mult.powi(rig_count as i32) * self.module.output_mult.powi(module_count as i32);
        let given =
            self.rig.given * PValue::from_usize(rig_count) + self.module.given * PValue::from_usize(module_count);
        fitted.output * output_mult - fitted.used + given.into_value()
    }
}

/// The best any item does alone.
struct BestChanges {
    output_mult: PValue,
    /// How much lower use gets, with what the item takes subtracted.
    given: PValue,
}
impl BestChanges {
    fn new() -> Self {
        Self {
            output_mult: PValue::ONE,
            given: PValue::ZERO,
        }
    }
}
