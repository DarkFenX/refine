use itertools::Itertools;

use crate::{
    ItemId, OptionExt,
    ad::AItemId,
    sol::SolCore,
    stats::StatRounding,
    svc::vast::ValOptionsInt,
    ud::UFitId,
    val::{ValEnabled, ValKind, ValOptions},
};

// These have nothing to do with other items, so a candidate which fails any of them alone is not
// used at all
const ITEM_KINDS: [ValKind; 6] = [
    ValKind::ItemVsShipKind,
    ValKind::ShipLimit,
    ValKind::CapitalModule,
    ValKind::RigSize,
    ValKind::SecZoneFitted,
    ValKind::SecZoneOnline,
];
// Some items can change these, so a candidate which fails them alone can still be used. Such items
// are fitted first, and after that more items do not help
const COUNT_LIMIT_KINDS: [ValKind; 3] = [ValKind::MaxGroupFitted, ValKind::MaxGroupOnline, ValKind::MaxTypeFitted];
const SHIP_LIMIT_KINDS: [ValKind; 3] = [ValKind::LowSlotCount, ValKind::RigSlotCount, ValKind::Calibration];
// Lack of these can be fixed at any point, by items which give more
const FITTING_OPTIMISTIC_KINDS: [ValKind; 2] = [ValKind::CpuOptimistic, ValKind::PowergridOptimistic];
const FITTING_PESSIMISTIC_KINDS: [ValKind; 2] = [ValKind::CpuPessimistic, ValKind::PowergridPessimistic];

/// Validations of what can be fitted.
///
/// Failures items of the fit have without any candidates are ignored, except for lack of CPU and
/// powergrid, since candidates can fix it. Skill requirements are not checked.
pub(in crate::api::fit::opt_dmg) struct OptDmgValidation {
    item: ValOptionsInt,
    count_limits: ValOptionsInt,
    item_and_hard_limits: ValOptionsInt,
    fitting: ValOptionsInt,
}

impl SolCore {
    /// Fit should have no candidates.
    pub(in crate::api::fit::opt_dmg) fn make_opt_dmg_validation(
        &mut self,
        fit_uid: UFitId,
        fitting_rounding: StatRounding,
    ) -> OptDmgValidation {
        let item_and_hard_limit_kinds = [&ITEM_KINDS[..], &COUNT_LIMIT_KINDS, &SHIP_LIMIT_KINDS].concat();
        let options = self.make_opt_dmg_val_options(&item_and_hard_limit_kinds, &[]);
        let result = self.internal_validate_fit_verbose(fit_uid, &options);
        // Lack of fitting is not requested, so it is never known
        let known_fails = result.iter_failed_item_ids().collect_vec();
        let fitting_kinds = match fitting_rounding {
            StatRounding::Optimistic => FITTING_OPTIMISTIC_KINDS,
            StatRounding::Pessimistic => FITTING_PESSIMISTIC_KINDS,
        };
        OptDmgValidation {
            item: self.make_opt_dmg_val_options(&ITEM_KINDS, &known_fails),
            count_limits: self.make_opt_dmg_val_options(&COUNT_LIMIT_KINDS, &known_fails),
            item_and_hard_limits: self.make_opt_dmg_val_options(&item_and_hard_limit_kinds, &known_fails),
            fitting: self.make_opt_dmg_val_options(&fitting_kinds, &known_fails),
        }
    }
    fn make_opt_dmg_val_options(&self, kinds: &[ValKind], known_fails: &[(ValKind, Vec<ItemId>)]) -> ValOptionsInt {
        let mut options = ValOptions::new(false).with_enabled(kinds.iter().copied());
        for (kind, item_ids) in known_fails.iter().filter(|(kind, _)| kinds.contains(kind)) {
            let enabled = ValEnabled::new().with_kfs(item_ids.iter().copied());
            options = options.with_override(*kind, OptionExt::EnabledExtended(enabled));
        }
        ValOptionsInt::from_pub(&options, self)
    }
    pub(in crate::api::fit::opt_dmg) fn is_opt_dmg_fit_allowed(
        &mut self,
        fit_uid: UFitId,
        validation: &OptDmgValidation,
    ) -> bool {
        self.internal_validate_fit_fast(fit_uid, &validation.item)
    }
    pub(in crate::api::fit::opt_dmg) fn is_opt_dmg_fit_within_count_limits(
        &mut self,
        fit_uid: UFitId,
        validation: &OptDmgValidation,
    ) -> bool {
        self.internal_validate_fit_fast(fit_uid, &validation.count_limits)
    }
    pub(in crate::api::fit::opt_dmg) fn is_opt_dmg_fit_within_hard_limits(
        &mut self,
        fit_uid: UFitId,
        validation: &OptDmgValidation,
    ) -> bool {
        self.internal_validate_fit_fast(fit_uid, &validation.item_and_hard_limits)
    }
    pub(in crate::api::fit::opt_dmg) fn has_opt_dmg_enough_fitting(
        &mut self,
        fit_uid: UFitId,
        validation: &OptDmgValidation,
    ) -> bool {
        self.internal_validate_fit_fast(fit_uid, &validation.fitting)
    }
}

impl SolCore {
    /// Checks if there can be a limit on count of items of a type, or of its group.
    pub(in crate::api::fit::opt_dmg) fn is_opt_dmg_type_limited(&self, type_aid: &AItemId) -> bool {
        self.u_data.get_rd().get_item_by_aid(type_aid).is_some_and(|r_item| {
            r_item.base.val_fitted_group_tracked
                || r_item.base.val_online_group_tracked
                || r_item.base.val_fitted_type_tracked
        })
    }
}
