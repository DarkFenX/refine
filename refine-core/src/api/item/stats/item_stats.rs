use crate::{
    err::basic::SupportedStatError,
    sol::{Savepoint, SolCore},
    ud::{UItemId, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Stats of an item.
pub struct ItemStats<'sol> {
    pub(in crate::api) sol: &'sol mut SolCore,
    pub(in crate::api) item_ukey: UUnifiedItemKey,
}
/// Stats of an item, with states of the item and items related to it switched up for the item to
/// apply its effects, e.g. modules are enabled, fighters are engaged.
///
/// States are rolled back when it is dropped.
pub struct SwitchedItemStats<'sol> {
    pub(in crate::api) sol: &'sol mut SolCore,
    pub(in crate::api) item_ukey: UUnifiedItemKey,
    // None when switching changed nothing
    pub(in crate::api) savepoint: Option<Savepoint>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> ItemStats<'sol> {
    /// Item which stats are requested for. Skills are not items, and have no stats.
    pub(in crate::api) fn get_uid(&self) -> Result<UItemId, SupportedStatError> {
        match self.item_ukey {
            UUnifiedItemKey::Item(item_uid) => Ok(item_uid),
            UUnifiedItemKey::Skill(skill_key) => Err(SupportedStatError {
                item_id: self.sol.internal_get_skill_item_id(skill_key),
            }),
        }
    }
    pub(in crate::api) fn new(sol: &'sol mut SolCore, item_ukey: UUnifiedItemKey) -> Self {
        Self { sol, item_ukey }
    }
}

impl<'sol> SwitchedItemStats<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, item_ukey: UUnifiedItemKey) -> Self {
        // Skills are not items, and have no states to switch
        let UUnifiedItemKey::Item(item_uid) = item_ukey else {
            return Self {
                sol,
                item_ukey,
                savepoint: None,
            };
        };
        let savepoint = sol.internal_active_stat_prepare(item_uid);
        let savepoint = match sol.undo.is_changed_since(&savepoint) {
            true => {
                sol.reuse.cseq_cache_switched.clear();
                Some(savepoint)
            }
            false => {
                sol.internal_tx_rollback(savepoint);
                None
            }
        };
        Self {
            sol,
            item_ukey,
            savepoint,
        }
    }
}
impl Drop for SwitchedItemStats<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking()
            && let Some(savepoint) = self.savepoint.take()
        {
            self.sol.internal_tx_rollback(savepoint);
        }
    }
}
