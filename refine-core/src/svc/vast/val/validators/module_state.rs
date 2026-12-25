use itertools::Itertools;

use crate::{
    ItemId, ModuleState,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde::Serialize),
    serde(transparent)
)]
#[derive(Clone)]
pub struct ValModuleStateIssue {
    /// Modules and their state info.
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub modules: Vec<ValModuleStateModuleInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValModuleStateModuleInfo {
    pub module_id: ItemId,
    /// Current module state.
    pub state: ModuleState,
    /// Highest state this module can be in.
    pub max_state: ModuleState,
}

impl ValIssueItemIterator for ValModuleStateIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.modules.iter().map(|module| module.module_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_module_state_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.mods_state.is_empty(),
            false => self.mods_state.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_module_state_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValModuleStateIssue> {
        let modules = self
            .mods_state
            .iter()
            .filter_map(
                |(&module_uid, module_info)| match opts.kfs_items.contains(&module_uid) {
                    true => None,
                    false => Some(ValModuleStateModuleInfo {
                        module_id: ctx.u_data.items.get_id_by_uid(module_uid),
                        state: module_info.state,
                        max_state: module_info.max_state,
                    }),
                },
            )
            .collect_vec();
        match modules.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValModuleStateIssue { modules }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast) struct ValModuleStateModuleStored {
    pub(in crate::svc::vast) state: ModuleState,
    pub(in crate::svc::vast) max_state: ModuleState,
}
