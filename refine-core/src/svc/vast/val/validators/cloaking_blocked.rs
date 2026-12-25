use crate::{
    Count, ItemId,
    svc::{
        Calc, SvcCtx,
        funcs::is_oattr_flag_set,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UFit, UItemId},
    util::RSet,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct ValCloakingBlockedIssue {
    /// Cloaks which are active, but their activation is blocked by something.
    pub module_ids: Vec<ItemId>,
}

impl ValIssueItemIterator for ValCloakingBlockedIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.module_ids.iter().copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_cloaking_blocked_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> bool {
        if !self.mods_active_cloaks.is_empty() && !self.can_fit_activate_cloaks(ctx, calc, fit.ship) {
            for espec in self.mods_active_cloaks.iter() {
                if !opts.kfs_items.contains(&espec.item_uid) {
                    return false;
                }
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_cloaking_blocked_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
        fit: &UFit,
    ) -> ValResult<ValCloakingBlockedIssue> {
        let mut module_ids = RSet::new();
        if !self.mods_active_cloaks.is_empty() && !self.can_fit_activate_cloaks(ctx, calc, fit.ship) {
            for espec in self.mods_active_cloaks.iter() {
                if !opts.kfs_items.contains(&espec.item_uid) {
                    module_ids.insert(ctx.u_data.items.get_id_by_uid(espec.item_uid));
                }
            }
        }
        match module_ids.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValCloakingBlockedIssue {
                module_ids: module_ids.into_iter().collect(),
            }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    fn can_fit_activate_cloaks(&self, ctx: &SvcCtx, calc: &mut Calc, ship_uid: Option<UItemId>) -> bool {
        if self.mods_fitted_cloaks > Count::ONE {
            return false;
        }
        if !self.mod_effects_disallow_cloak.is_empty() {
            return false;
        }
        if !self.mods_active_block_cloak.is_empty() {
            return false;
        }
        if let Some(ship_uid) = ship_uid
            && !can_ship_cloak(ctx, calc, ship_uid)
        {
            return false;
        }
        true
    }
}

fn can_ship_cloak(ctx: &SvcCtx, calc: &mut Calc, ship_uid: UItemId) -> bool {
    is_oattr_flag_set(ctx, calc, ship_uid, ctx.ac().can_cloak).unwrap_or(true)
        && !is_oattr_flag_set(ctx, calc, ship_uid, ctx.ac().disallow_cloaking).unwrap_or(false)
}
