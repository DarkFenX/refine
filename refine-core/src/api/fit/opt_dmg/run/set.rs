use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

use super::fitting::AddedFitting;
use crate::{
    PValue,
    api::fit::opt_dmg::{
        search::{Room, SearchBasis, SearchCandidates, SearchTables},
        support::{OptDmgFitting, OptDmgSet},
    },
};

/// Set of fixed candidates, and everything needed to find modules for the remaining slots.
pub(in crate::api::fit::opt_dmg) struct PreparedSet {
    pub(in crate::api::fit::opt_dmg) set: OptDmgSet,
    pub(super) price: PValue,
    /// Damage without free modules.
    pub(super) dps: PValue,
    pub(super) slot_count: usize,
    pub(super) fitting: OptDmgFitting,
    /// Modules to pick from.
    pub(in crate::api::fit::opt_dmg) candidates: Arc<SearchCandidates>,
    /// Not there if there is nothing to pick from.
    pub(super) basis: Option<SearchBasis>,
}

/// Search for the best modules for a set.
pub(in crate::api::fit::opt_dmg) struct SetSearch {
    pub(in crate::api::fit::opt_dmg) set: Arc<PreparedSet>,
    pub(in crate::api::fit::opt_dmg) added: AddedFitting,
    pub(in crate::api::fit::opt_dmg) tables: Arc<SearchTables>,
    /// What there is for free modules.
    pub(in crate::api::fit::opt_dmg) room: Room,
    // Those which are not done yet
    task_count: AtomicUsize,
    is_stopped: AtomicBool,
}
impl SetSearch {
    /// CPU and powergrid rarely matter, but with them it is harder to tell which candidates are not
    /// needed. That is why they are left out at first.
    pub(super) fn new(set: Arc<PreparedSet>, added: AddedFitting, budget: PValue, has_resources: bool) -> Self {
        let room = Room::new(budget - set.price - added.price, added.fitting);
        let basis = set.basis.as_ref().unwrap();
        let tables = basis.get_tables(added.slot_count, room, has_resources, budget);
        Self {
            set,
            added,
            tables,
            room,
            // The start
            task_count: AtomicUsize::new(1),
            is_stopped: AtomicBool::new(false),
        }
    }
    pub(in crate::api::fit::opt_dmg) fn get_basis(&self) -> &SearchBasis {
        self.set.basis.as_ref().unwrap()
    }
    /// Iterate over positions of candidates which are fitted for the whole search.
    pub(in crate::api::fit::opt_dmg) fn iter_fixed(&self) -> impl Iterator<Item = usize> {
        self.set.set.indexes.iter().chain(&self.added.indexes).copied()
    }
    pub(in crate::api::fit::opt_dmg) fn get_slot_count(&self) -> usize {
        self.added.slot_count
    }
    /// Stops everyone, when it is known that the best set can't be found.
    pub(in crate::api::fit::opt_dmg) fn stop(&self) {
        self.is_stopped.store(true, Ordering::Relaxed);
    }
    pub(in crate::api::fit::opt_dmg) fn is_stopped(&self) -> bool {
        self.is_stopped.load(Ordering::Relaxed)
    }
    pub(super) fn add_task_count(&self, count: usize) {
        self.task_count.fetch_add(count, Ordering::Relaxed);
    }
    /// Returns true if it was the last one.
    pub(super) fn finish_task(&self) -> bool {
        self.task_count.fetch_sub(1, Ordering::AcqRel) == 1
    }
}
