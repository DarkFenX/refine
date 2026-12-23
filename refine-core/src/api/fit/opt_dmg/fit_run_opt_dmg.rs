use std::ops::Range;

use super::{plan::OptDmgPlan, result::OptDmgResult, support::OptDmgPlanCandidate};
use crate::{
    AddMode, Fit, ModuleRack, RemoveMode,
    sol::SolCore,
    ud::{UFitId, UItemId, UItemMutationRequest},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Evaluates combinations with indexes in the range, and returns the best one which is within
    /// budget and passes validation.
    pub fn run_opt_dmg(&mut self, plan: &OptDmgPlan, indexes: Range<u64>) -> Result<OptDmgResult, OptDmgRunError> {
        self.sol.internal_run_opt_dmg(self.uid, plan, indexes)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OptDmgRunError {
    #[error("no combination indexes in the range")]
    EmptyIndexRange,
    #[error("no combination in the range is within budget and passes validation")]
    NoValidCombination,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(super) fn internal_run_opt_dmg(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        indexes: Range<u64>,
    ) -> Result<OptDmgResult, OptDmgRunError> {
        let end = indexes.end.min(plan.get_combination_count().unwrap_or(0));
        let mut combination = match plan.first_combination(indexes.start) {
            Some(combination) if indexes.start < end => combination,
            _ => return Err(OptDmgRunError::EmptyIndexRange),
        };
        self.internal_with_unrecorded_changes(|sol| {
            sol.reuse.merged_items_cache.clear();
            // Candidate index and module in each free slot; changed in place between combinations
            let mut slots: Vec<Option<(u16, UItemId)>> = vec![None; plan.slot_count];
            let mut index = indexes.start;
            let mut best: Option<OptDmgResult> = None;
            loop {
                let values = combination.values();
                let price = plan.get_combination_price(values);
                if price <= plan.budget
                    && sol.set_opt_dmg_slots(fit_uid, plan, &mut slots, values)
                    && sol.internal_validate_fit_fast(fit_uid, &plan.val_options)
                {
                    let dps = sol.internal_get_opt_dmg_stat(fit_uid, plan);
                    let is_better = match &best {
                        Some(best) => dps > best.dps || (dps == best.dps && price < best.price),
                        None => true,
                    };
                    if is_better {
                        best = Some(OptDmgResult::new(plan, values, price, dps));
                    }
                }
                index += 1;
                if index >= end || !combination.advance() {
                    break;
                }
            }
            for (_, module_uid) in slots.into_iter().flatten() {
                sol.internal_remove_module(module_uid, RemoveMode::Free);
            }
            best.ok_or(OptDmgRunError::NoValidCombination)
        })
    }
    /// Put the combination's candidates into the slots, changing only slots which differ.
    ///
    /// Returns bool which tells if operation succeeded or failed.
    pub(super) fn set_opt_dmg_slots(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        slots: &mut [Option<(u16, UItemId)>],
        values: &[u16],
    ) -> bool {
        for (slot, &value) in slots.iter_mut().zip(values) {
            match (*slot, value) {
                (None, 0) => (),
                (Some((current, _)), _) if current == value => (),
                (Some((_, module_uid)), 0) => {
                    self.reuse.merged_items_cache.clear();
                    self.internal_remove_module(module_uid, RemoveMode::Free);
                    *slot = None;
                }
                (Some((current, module_uid)), _) => {
                    let old = &plan.candidates[usize::from(current - 1)];
                    let new = &plan.candidates[usize::from(value - 1)];
                    match (&old.mutation, &new.mutation) {
                        (None, None) => {
                            if new.type_aid != old.type_aid {
                                self.reuse.merged_items_cache.clear();
                                self.internal_set_module_type_aid(module_uid, new.type_aid);
                            }
                        }
                        // Mutated items of the same mutated type differ only in attribute values;
                        // base type and mutator are changed only when they differ, since neighbors
                        // mostly share them
                        (Some(old_mutation), Some(new_mutation))
                            if old_mutation.mutated_type_aid == new_mutation.mutated_type_aid =>
                        {
                            if new.type_aid != old.type_aid {
                                self.internal_set_module_type_aid(module_uid, new.type_aid);
                            }
                            if new_mutation.mutator_aid != old_mutation.mutator_aid
                                && self
                                    .internal_set_module_mutator_aid(module_uid, new_mutation.mutator_aid)
                                    .is_err()
                            {
                                return false;
                            }
                            if self
                                .internal_change_module_mutation_attrs_unrecorded(module_uid, &new_mutation.attrs)
                                .is_err()
                            {
                                return false;
                            }
                        }
                        _ => {
                            self.internal_remove_module(module_uid, RemoveMode::Free);
                            *slot = None;
                            match self.add_opt_dmg_module(fit_uid, new) {
                                Some(module_uid) => *slot = Some((value, module_uid)),
                                None => return false,
                            }
                            continue;
                        }
                    }
                    if new.state != old.state {
                        self.reuse.merged_items_cache.clear();
                        self.internal_set_module_state(module_uid, new.state);
                    }
                    *slot = Some((value, module_uid));
                }
                (None, _) => {
                    let candidate = &plan.candidates[usize::from(value - 1)];
                    match self.add_opt_dmg_module(fit_uid, candidate) {
                        Some(module_uid) => *slot = Some((value, module_uid)),
                        None => return false,
                    }
                }
            }
        }
        true
    }
    pub(super) fn add_opt_dmg_module(&mut self, fit_uid: UFitId, candidate: &OptDmgPlanCandidate) -> Option<UItemId> {
        let mutation = candidate.mutation.as_ref().map(|mutation| UItemMutationRequest {
            mutator_type_aid: mutation.mutator_aid,
            attrs: mutation.attrs.clone(),
        });
        self.reuse.merged_items_cache.clear();
        // Fails if the fit was changed after the plan was made, so that there is no free position
        self.internal_add_module(
            fit_uid,
            ModuleRack::Low,
            AddMode::Equip,
            candidate.type_aid,
            candidate.state,
            mutation,
            None,
        )
        .ok()
    }
}
