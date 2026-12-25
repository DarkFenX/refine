use crate::{
    ItemId,
    svc::{
        Calc, SvcCtx,
        funcs::is_attr_flag_set,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct ValActivationBlockedIssue {
    /// Modules which are active, but their activation is blocked by something.
    pub module_ids: Vec<ItemId>,
}

impl ValIssueItemIterator for ValActivationBlockedIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.module_ids.iter().copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_activation_blocked_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        if let Some(block_attr_rid) = ctx.ac().activation_blocked {
            for &item_uid in self.mods_active.iter() {
                if is_attr_flag_set(ctx, calc, item_uid, block_attr_rid).unwrap_or(false)
                    && !opts.kfs_items.contains(&item_uid)
                {
                    return false;
                }
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_activation_blocked_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValActivationBlockedIssue> {
        let mut module_ids = Vec::new();
        if let Some(block_attr_rid) = ctx.ac().activation_blocked {
            for &item_uid in self.mods_active.iter() {
                if is_attr_flag_set(ctx, calc, item_uid, block_attr_rid).unwrap_or(false)
                    && !opts.kfs_items.contains(&item_uid)
                {
                    module_ids.push(ctx.u_data.items.get_id_by_uid(item_uid));
                }
            }
        }
        match module_ids.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValActivationBlockedIssue { module_ids }),
        }
    }
}
