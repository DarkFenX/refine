use std::sync::{Arc, Mutex, OnceLock};

use super::{
    formulas::Formulas,
    items::{SearchCandidates, SearchItems},
    prices::Prices,
    space::{Room, SearchSpace, SpaceKey},
};
use crate::{PValue, api::fit::opt_dmg::plan::OptDmgPlan, sol::SolCore, ud::UFitId};

// Real ships have no more than 8 slots
const MAX_SLOTS: usize = 32;

/// What a search is prepared for. Fixed candidates have to be fitted.
#[derive(Copy, Clone)]
pub(in crate::api::fit::opt_dmg) struct SearchInput<'a> {
    pub(in crate::api::fit::opt_dmg) plan: &'a OptDmgPlan,
    pub(in crate::api::fit::opt_dmg) slot_count: usize,
    pub(in crate::api::fit::opt_dmg) candidates: &'a SearchCandidates,
    // Smooth one, without candidates
    pub(in crate::api::fit::opt_dmg) base_dps: PValue,
    /// Types of candidates which were measured with the same fixed ones. For the rest, it is known
    /// that fixed ones do not change them.
    pub(in crate::api::fit::opt_dmg) measured_types: &'a [usize],
}

/// Everything the search needs to know about candidates with some fixed ones.
pub(in crate::api::fit::opt_dmg) struct SearchBasis {
    pub(super) items: Arc<SearchItems>,
    pub(super) formulas: Formulas,
    // There are just a few of them, since searches with different ways to get CPU and powergrid
    // mostly share them
    tables: Mutex<Vec<Arc<SearchTables>>>,
}
impl SearchBasis {
    /// Get tables for a search. The whole budget is only used as a scale, different sets share
    /// tables.
    pub(in crate::api::fit::opt_dmg) fn get_tables(
        &self,
        slot_count: usize,
        room: Room,
        has_resources: bool,
        budget: PValue,
    ) -> Arc<SearchTables> {
        let key = SpaceKey::new(&self.items, slot_count, room, has_resources);
        let mut all_tables = self.tables.lock().unwrap();
        if let Some(tables) = all_tables.iter().find(|tables| tables.space.key == key) {
            return tables.clone();
        }
        let space = self.items.get_space(key, budget);
        let tables = Arc::new(SearchTables {
            formula_indexes: (space.splits.iter())
                .map(|split| self.formulas.get_index(split.set_counts.iter().copied()))
                .collect(),
            prices: (0..self.formulas.get_count()).map(|_| OnceLock::new()).collect(),
            space,
        });
        all_tables.push(tables.clone());
        tables
    }
}

/// Tables which depend on formulas.
pub(in crate::api::fit::opt_dmg) struct SearchTables {
    pub(super) space: Arc<SearchSpace>,
    /// Formula all sets of a split have.
    pub(super) formula_indexes: Vec<usize>,
    // [formula], made when they are needed
    prices: Vec<OnceLock<Option<Prices>>>,
}
impl SearchTables {
    pub(super) fn get_prices(&self, basis: &SearchBasis, formula_index: usize, slot_count: usize) -> Option<&Prices> {
        self.prices[formula_index]
            .get_or_init(|| Prices::try_new(&basis.items, &self.space, basis.formulas.get(formula_index), slot_count))
            .as_ref()
    }
}

impl SolCore {
    /// Returns nothing if candidates are not suitable for the search.
    pub(in crate::api::fit::opt_dmg) fn make_opt_dmg_search_basis(
        &mut self,
        fit_uid: UFitId,
        input: &SearchInput,
    ) -> Option<SearchBasis> {
        let candidates = &input.candidates.list;
        if candidates.is_empty() || candidates.iter().any(|candidate| candidate.alone.is_unusual()) {
            return None;
        }
        if input.slot_count == 0 || input.slot_count > MAX_SLOTS {
            return None;
        }
        let (items, formulas) = self.make_opt_dmg_formulas(fit_uid, input)?;
        Some(SearchBasis {
            items,
            formulas,
            tables: Mutex::new(Vec::new()),
        })
    }
}
