use crate::{
    ItemId,
    svc::{Calc, SvcCtx, funcs::is_attr_flag_set, vast::VastFitData},
    ud::UItemId,
    util::RSet,
    val::{ValFailItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct ValActivationBlockedFail {
    /// Modules which are active, but their activation is blocked by something.
    pub module_ids: Vec<ItemId>,
}

impl ValFailItemIterator for ValActivationBlockedFail {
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
        kfs: &RSet<UItemId>,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> bool {
        if let Some(block_attr_rid) = ctx.ac().activation_blocked {
            for &item_uid in self.mods_active.iter() {
                if is_attr_flag_set(ctx, calc, item_uid, block_attr_rid).unwrap_or(false) && !kfs.contains(&item_uid) {
                    return false;
                }
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_activation_blocked_verbose(
        &self,
        kfs: &RSet<UItemId>,
        ctx: &SvcCtx,
        calc: &mut Calc,
    ) -> ValResult<ValActivationBlockedFail> {
        let mut module_ids = Vec::new();
        if let Some(block_attr_rid) = ctx.ac().activation_blocked {
            for &item_uid in self.mods_active.iter() {
                if is_attr_flag_set(ctx, calc, item_uid, block_attr_rid).unwrap_or(false) && !kfs.contains(&item_uid) {
                    module_ids.push(ctx.u_data.items.ext_id_by_int_id(item_uid));
                }
            }
        }
        match module_ids.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValActivationBlockedFail { module_ids }),
        }
    }
}
