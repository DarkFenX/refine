use super::{
    candidate::OptDmgCandidate,
    plan::OptDmgPlan,
    stat_options::OptDmgStatOptions,
    support::{OptDmgPlanCandidate, SlotCombination},
};
use crate::{
    AddMode, Count, DetectedItemKind, Fit, ModuleRack, ModuleState, OrderedPos, PValue, RemoveMode,
    err::basic::{ItemFoundError, ItemReceiveProjError},
    sol::SolCore,
    svc::vast::ValOptionsInt,
    ud::{ProjecteeUidError, UFitId},
    val::ValOptions,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Prefilters candidates and plans their combinations.
    pub fn plan_opt_dmg(
        &mut self,
        candidates: &[OptDmgCandidate],
        budget: PValue,
        slot_limit: Option<Count>,
        stat_options: &OptDmgStatOptions,
        val_options: &ValOptions,
    ) -> Result<OptDmgPlan, OptDmgPlanError> {
        let int_val_options = ValOptionsInt::from_pub(val_options, self.sol);
        self.sol
            .internal_plan_opt_dmg(self.uid, candidates, budget, slot_limit, stat_options, int_val_options)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum OptDmgPlanError {
    #[error(transparent)]
    ProjecteeNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ProjecteeCantTakeProjs(#[from] ItemReceiveProjError),
    #[error("too many combinations of candidates for the free slots")]
    TooManyCombinations,
    #[error("fit fails validation with the free slots empty")]
    FitFailsValidation,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn internal_plan_opt_dmg(
        &mut self,
        fit_uid: UFitId,
        candidates: &[OptDmgCandidate],
        budget: PValue,
        slot_limit: Option<Count>,
        stat_options: &OptDmgStatOptions,
        val_options: ValOptionsInt,
    ) -> Result<OptDmgPlan, OptDmgPlanError> {
        let projectee_uid =
            match stat_options.projectee_item_id {
                Some(projectee_item_id) => Some(self.u_data.get_projectee_uid(projectee_item_id).map_err(
                    |uid_err| match uid_err {
                        ProjecteeUidError::ProjecteeNotFound(e) => OptDmgPlanError::from(e),
                        ProjecteeUidError::ProjecteeCantTakeProjs(e) => OptDmgPlanError::from(e),
                    },
                )?),
                None => None,
            };
        let mut plan = OptDmgPlan {
            slot_count: self.get_opt_dmg_slot_count(fit_uid, slot_limit),
            budget,
            item_kinds: stat_options.item_kinds,
            time_options: stat_options.time_options,
            crit_options: stat_options.crit_options,
            projectee_uid,
            val_options,
            candidates: Vec::new(),
            combination_count: 0,
        };
        // Candidates only take resources, so no combination can pass validation if the fit fails it
        if !self.internal_validate_fit_fast(fit_uid, &plan.val_options) {
            return Err(OptDmgPlanError::FitFailsValidation);
        }
        let filtered = self.internal_with_unrecorded_changes(|sol| {
            let base_dps = sol.internal_get_opt_dmg_stat(fit_uid, &plan);
            let mut filtered = Vec::new();
            for candidate in candidates {
                // Basic filter by price for a single item
                if candidate.price > plan.budget {
                    continue;
                }
                // Ignore items which do not exist on current data source
                let type_aid = candidate.type_id.into_aid();
                let Some(r_item) = sol.u_data.r_data.get_item_by_aid(&type_aid) else {
                    continue;
                };
                // Ignore items which are not detected as low slot items
                if r_item.base.detected_kind != Some(DetectedItemKind::ModuleLow) {
                    continue;
                }
                // Limit state by online
                let state = ModuleState::from_r_state(r_item.base.max_state.min(ModuleState::Online.into_r_state()));
                // Ignore modules which cannot be added
                let Ok(module_uid) =
                    sol.internal_add_module(fit_uid, ModuleRack::Low, AddMode::Equip, type_aid, state, None, None)
                else {
                    continue;
                };
                // Ignore modules which fail validation and do not increase DPS
                let keep = sol.internal_validate_fit_fast(fit_uid, &plan.val_options)
                    && sol.internal_get_opt_dmg_stat(fit_uid, &plan) > base_dps;
                sol.internal_remove_module(module_uid, RemoveMode::Free);
                if keep {
                    filtered.push(OptDmgPlanCandidate {
                        type_aid,
                        state,
                        price: candidate.price,
                    });
                }
            }
            filtered
        });
        plan.combination_count =
            SlotCombination::count(filtered.len(), plan.slot_count).ok_or(OptDmgPlanError::TooManyCombinations)?;
        if filtered.len() > usize::from(u16::MAX) {
            return Err(OptDmgPlanError::TooManyCombinations);
        }
        plan.candidates = filtered;
        Ok(plan)
    }
    // Free low slots of the fit, no more than the limit if the caller set it
    fn get_opt_dmg_slot_count(&mut self, fit_uid: UFitId, slot_limit: Option<Count>) -> usize {
        let fit = self.u_data.fits.get(fit_uid);
        let total = self.svc.get_stat_fit_low_slots(&self.u_data, fit_uid, fit).total;
        // Modules are added to first free positions, so gaps between fitted modules count as free,
        // and modules past the last slot take none
        let free = match total {
            Some(total) => {
                // Slot stats cap total at the position count, where every position is below it
                let fitted = match OrderedPos::from_usize_checked(total.into_u32() as usize) {
                    Ok(total_pos) => fit.mods_low.item_count_before(total_pos),
                    Err(_) => fit.mods_low.item_count(),
                } as u32;
                total.into_u32().saturating_sub(fitted)
            }
            None => 0,
        };
        match slot_limit {
            Some(slot_limit) => free.min(slot_limit.into_u32()) as usize,
            None => free as usize,
        }
    }
}
