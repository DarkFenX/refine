use std::ops::Range;

use super::{plan::OptDmgPlan, result::OptDmgResult};
use crate::{
    AddMode, Fit, ItemTypeId, ModuleRack, PValue, RemoveMode,
    sol::SolCore,
    ud::{UFitId, UItemId},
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
        let end = indexes.end.min(plan.combination_count);
        if indexes.start >= end {
            return Err(OptDmgRunError::EmptyIndexRange);
        }
        self.internal_with_unrecorded_changes(|sol| {
            // Candidate index and module in each free slot; changed in place between combinations
            let mut slots: Vec<Option<(u16, UItemId)>> = vec![None; plan.slot_count];
            let mut combination = plan.first_combination(indexes.start);
            let mut index = indexes.start;
            let mut best: Option<OptDmgResult> = None;
            loop {
                let values = combination.values();
                let price = values
                    .iter()
                    .filter(|&&value| value > 0)
                    .fold(PValue::ZERO, |price, &value| {
                        price + plan.candidates[usize::from(value - 1)].price
                    });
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
                        best = Some(OptDmgResult {
                            type_ids: values
                                .iter()
                                .filter(|&&value| value > 0)
                                .map(|&value| ItemTypeId::from_aid(plan.candidates[usize::from(value - 1)].type_aid))
                                .collect(),
                            price,
                            dps,
                            combination_index: index,
                        });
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
    fn set_opt_dmg_slots(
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
                    self.internal_remove_module(module_uid, RemoveMode::Free);
                    *slot = None;
                }
                (Some((current, module_uid)), _) => {
                    let old = &plan.candidates[usize::from(current - 1)];
                    let new = &plan.candidates[usize::from(value - 1)];
                    self.internal_set_module_type_aid(module_uid, new.type_aid);
                    if new.state != old.state {
                        self.internal_set_module_state(module_uid, new.state);
                    }
                    *slot = Some((value, module_uid));
                }
                (None, _) => {
                    let candidate = &plan.candidates[usize::from(value - 1)];
                    match self.internal_add_module(
                        fit_uid,
                        ModuleRack::Low,
                        AddMode::Equip,
                        candidate.type_aid,
                        candidate.state,
                        None,
                        None,
                    ) {
                        Ok(module_uid) => *slot = Some((value, module_uid)),
                        // With just unwrap it can crash in some cases if fit was modified between
                        // making the plan and running the optimization
                        Err(..) => return false,
                    }
                }
            }
        }
        true
    }
}
