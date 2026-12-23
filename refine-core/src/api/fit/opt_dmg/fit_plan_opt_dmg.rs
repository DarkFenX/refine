use itertools::Itertools;

use super::{
    candidate_mutated::OptDmgCandidateMutated,
    candidate_unlimited::OptDmgCandidateUnlimited,
    plan::OptDmgPlan,
    stat_options::OptDmgStatOptions,
    support::{OptDmgPlanCandidate, OptDmgPlanMutation, SlotCombinationCounts},
};
use crate::{
    AddMode, Count, DetectedItemKind, Fit, ModuleRack, ModuleState, OrderedPos, PValue, RemoveMode, UnitInterval,
    ad::{AAttrId, AItemId},
    err::basic::{ItemFoundError, ItemReceiveProjError},
    sol::SolCore,
    svc::vast::ValOptionsInt,
    ud::{ProjecteeUidError, UAttrMutationRequest, UFitId, UItemMutationRequest},
    val::ValOptions,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Prefilters candidates and plans their combinations.
    pub fn plan_opt_dmg(
        &mut self,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        slot_limit: Option<Count>,
        stat_options: &OptDmgStatOptions,
        val_options: &ValOptions,
    ) -> Result<OptDmgPlan, OptDmgPlanError> {
        let int_val_options = ValOptionsInt::from_pub(val_options, self.sol);
        self.sol.internal_plan_opt_dmg(
            self.uid,
            candidates_unlimited,
            candidates_mutated,
            budget,
            slot_limit,
            stat_options,
            int_val_options,
        )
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
struct PrefilteredMutated {
    input_index: usize,
    base_type_aid: AItemId,
    mutator_type_aid: AItemId,
    mutated_type_aid: AItemId,
    state: ModuleState,
    price: PValue,
    rolls: Vec<(AAttrId, UnitInterval)>,
}

impl SolCore {
    fn internal_plan_opt_dmg(
        &mut self,
        fit_uid: UFitId,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
        budget: PValue,
        slot_limit: Option<Count>,
        stat_options: &OptDmgStatOptions,
        val_options: ValOptionsInt,
    ) -> Result<OptDmgPlan, OptDmgPlanError> {
        // Check situations which can fail whole fetch later right away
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
        // Candidates only take resources, so no combination can pass validation if the fit fails it
        if !self.internal_validate_fit_fast(fit_uid, &val_options) {
            return Err(OptDmgPlanError::FitFailsValidation);
        }
        let slot_count = self.get_opt_dmg_slot_count(fit_uid, slot_limit);
        let mut plan = OptDmgPlan {
            slot_count,
            budget,
            item_kinds: stat_options.item_kinds,
            time_options: stat_options.time_options,
            crit_options: stat_options.crit_options,
            projectee_uid,
            val_options,
            candidates: Vec::new(),
            // Replaced once candidates are known
            combination_counts: SlotCombinationCounts::try_make(0, 0, 0).unwrap(),
        };
        let (mut filtered, mut mutated) = self.internal_with_unrecorded_changes(|sol| {
            sol.reuse.merged_items_cache.clear();
            let base_dps = sol.internal_get_opt_dmg_stat(fit_uid, &plan);
            let mut filtered = Vec::new();
            // Prefilter unlimited item types
            for candidate_unlimited in candidates_unlimited {
                if candidate_unlimited.price > plan.budget {
                    continue;
                }
                let type_aid = candidate_unlimited.type_id.into_aid();
                if let Some((state, _)) = sol.prefilter_opt_dmg_candidate(fit_uid, &plan, base_dps, type_aid, None) {
                    filtered.push(OptDmgPlanCandidate {
                        type_aid,
                        state,
                        price: candidate_unlimited.price,
                        mutation: None,
                    });
                }
            }
            // Prefilter mutated items
            let mut mutated = Vec::new();
            for (input_index, candidate_mutated) in candidates_mutated.iter().enumerate() {
                if candidate_mutated.price > plan.budget {
                    continue;
                }
                // The first roll of an attribute is used
                let rolls = candidate_mutated
                    .rolls
                    .iter()
                    .map(|&(attr_id, roll)| (attr_id.into_aid(), roll))
                    .unique_by(|(attr_aid, _)| *attr_aid)
                    .collect_vec();
                let base_type_aid = candidate_mutated.base_type_id.into_aid();
                let mutator_type_aid = candidate_mutated.mutator_type_id.into_aid();
                let mutation_request = UItemMutationRequest {
                    mutator_type_aid,
                    attrs: rolls
                        .iter()
                        .map(|&(attr_aid, roll)| UAttrMutationRequest {
                            attr_aid,
                            roll: Some(roll),
                        })
                        .collect(),
                };
                if let Some((state, mutated_type_aid)) =
                    sol.prefilter_opt_dmg_candidate(fit_uid, &plan, base_dps, base_type_aid, Some(mutation_request))
                {
                    mutated.push(PrefilteredMutated {
                        input_index,
                        base_type_aid,
                        mutator_type_aid,
                        mutated_type_aid,
                        state,
                        price: candidate_mutated.price,
                        rolls,
                    });
                }
            }
            (filtered, mutated)
        });
        plan.combination_counts = SlotCombinationCounts::try_make(filtered.len(), mutated.len(), plan.slot_count)
            .ok_or(OptDmgPlanError::TooManyCombinations)?;
        // Mutated candidates are sorted to minimize cost of switching items in-place. From the
        // cheapest to the most expensive:
        // - same base type & mutator type (just attributes are switched);
        // - different base type or different mutator type, but same mutated type;
        // - different mutated type.
        mutated.sort_by_key(|candidate| {
            (
                candidate.mutated_type_aid,
                candidate.base_type_aid,
                candidate.mutator_type_aid,
            )
        });
        for group in mutated.chunk_by(|a, b| a.mutated_type_aid == b.mutated_type_aid) {
            let mutated_type_aid = group[0].mutated_type_aid;
            // For every mutated type, compose a list of attributes any of its candidates has a roll
            // for. Candidates of one type replace each other in place and keep rolls they do not
            // set, so each one sets all of them, without a roll where it has none
            let attr_aids: Vec<AAttrId> = group
                .iter()
                .flat_map(|candidate| candidate.rolls.iter().map(|(attr_aid, _)| *attr_aid))
                .unique()
                .collect();
            for candidate_mutated in group {
                filtered.push(OptDmgPlanCandidate {
                    type_aid: candidate_mutated.base_type_aid,
                    state: candidate_mutated.state,
                    price: candidate_mutated.price,
                    mutation: Some(OptDmgPlanMutation {
                        input_index: candidate_mutated.input_index,
                        mutated_type_aid,
                        mutator_aid: candidate_mutated.mutator_type_aid,
                        attrs: attr_aids
                            .iter()
                            .map(|&attr_aid| UAttrMutationRequest {
                                attr_aid,
                                roll: candidate_mutated
                                    .rolls
                                    .iter()
                                    .find(|(rolled_aid, _)| *rolled_aid == attr_aid)
                                    .map(|(_, roll)| *roll),
                            })
                            .collect(),
                    }),
                });
            }
        }
        plan.candidates = filtered;
        Ok(plan)
    }
    // Checks a candidate alone: returns its state and type it is rendered as if it is kept
    fn prefilter_opt_dmg_candidate(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        base_dps: PValue,
        type_aid: AItemId,
        mutation: Option<UItemMutationRequest>,
    ) -> Option<(ModuleState, AItemId)> {
        // Ignore items which do not exist on current data source, or are not detected as low slot
        // items
        let r_item = self.u_data.get_rd().get_item_by_aid(&type_aid)?;
        if r_item.base.detected_kind != Some(DetectedItemKind::ModuleLow) {
            return None;
        }
        let is_mutated = mutation.is_some();
        // Limit state by online
        let mut state = ModuleState::from_r_state(r_item.base.max_state.min(ModuleState::Online.into_r_state()));
        // Ignore modules which cannot be added
        let module_uid = self
            .internal_add_module(
                fit_uid,
                ModuleRack::Low,
                AddMode::Equip,
                type_aid,
                state,
                mutation,
                None,
            )
            .ok()?;
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        let rendered_type_aid = u_module.get_rendered_type_aid();
        let mut keep = true;
        if is_mutated {
            // Ignore mutations which do not apply, and mutated items which are not low slot items
            match u_module.get_r_item_base() {
                Some(r_item_base)
                    if u_module.get_mutation_data().is_some_and(|v| v.is_effective())
                        && r_item_base.detected_kind == Some(DetectedItemKind::ModuleLow) =>
                {
                    let mutated_state =
                        ModuleState::from_r_state(r_item_base.max_state.min(ModuleState::Online.into_r_state()));
                    if mutated_state != state {
                        state = mutated_state;
                        self.internal_set_module_state(module_uid, state);
                    }
                }
                _ => keep = false,
            }
        }
        // Ignore modules which fail validation or do not increase DPS
        self.reuse.merged_items_cache.clear();
        keep = keep
            && self.internal_validate_fit_fast(fit_uid, &plan.val_options)
            && self.internal_get_opt_dmg_stat(fit_uid, plan) > base_dps;
        self.internal_remove_module(module_uid, RemoveMode::Free);
        keep.then_some((state, rendered_type_aid))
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
