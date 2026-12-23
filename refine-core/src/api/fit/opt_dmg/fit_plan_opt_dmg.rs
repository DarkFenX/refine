use itertools::Itertools;

use super::{
    candidate_mutated::OptDmgCandidateMutated,
    candidate_unlimited::OptDmgCandidateUnlimited,
    plan::{OptDmgPlan, make_smooth_time_options},
    search::{OptDmgAlone, OptDmgCandidateTypes},
    stat_options::OptDmgStatOptions,
    support::{OptDmgBase, OptDmgPlanCandidate, OptDmgPlanMutation, SlotCombinationCounts},
};
use crate::{
    AddMode, Count, DetectedItemKind, Fit, ModuleRack, ModuleState, OrderedPos, PValue, RemoveMode, UnitInterval,
    ad::{AAttrId, AItemId},
    sol::SolCore,
    svc::vast::ValOptionsInt,
    ud::{UAttrMutationRequest, UFitId, UItemMutationRequest},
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
    #[error("too many combinations of candidates for the free slots")]
    TooManyCombinations,
    #[error("fit fails validation with the free slots empty")]
    FitFailsValidation,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
struct Prefiltered {
    state: ModuleState,
    // Type a candidate is rendered as
    rendered_type_aid: AItemId,
    alone: OptDmgAlone,
}

struct PrefilteredMutated {
    input_index: usize,
    base_type_aid: AItemId,
    mutator_type_aid: AItemId,
    mutated_type_aid: AItemId,
    state: ModuleState,
    price: PValue,
    rolls: Vec<(AAttrId, UnitInterval)>,
    alone: OptDmgAlone,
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
            smooth_time_options: make_smooth_time_options(stat_options.time_options),
            crit_options: stat_options.crit_options,
            val_options,
            candidates: Vec::new(),
            // Filled once candidates are known
            combination_counts: None,
            search_basis: None,
        };
        self.reuse.merged_items_cache.clear();
        let base = self.get_opt_dmg_base(fit_uid, &plan);
        let mut types = OptDmgCandidateTypes::default();
        let (filtered, mut mutated) = self.internal_with_unrecorded_changes(|sol| {
            let mut filtered = Vec::new();
            // Prefilter unlimited item types
            for candidate_unlimited in candidates_unlimited {
                if candidate_unlimited.price > plan.budget {
                    continue;
                }
                let type_aid = candidate_unlimited.type_id.into_aid();
                if let Some(prefiltered) =
                    sol.prefilter_opt_dmg_candidate(fit_uid, &plan, &base, &mut types, type_aid, None)
                {
                    let candidate = OptDmgPlanCandidate {
                        type_aid,
                        state: prefiltered.state,
                        price: candidate_unlimited.price,
                        mutation: None,
                    };
                    filtered.push((candidate, prefiltered.alone));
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
                if let Some(prefiltered) = sol.prefilter_opt_dmg_candidate(
                    fit_uid,
                    &plan,
                    &base,
                    &mut types,
                    base_type_aid,
                    Some(mutation_request),
                ) {
                    mutated.push(PrefilteredMutated {
                        input_index,
                        base_type_aid,
                        mutator_type_aid,
                        mutated_type_aid: prefiltered.rendered_type_aid,
                        state: prefiltered.state,
                        price: candidate_mutated.price,
                        rolls,
                        alone: prefiltered.alone,
                    });
                }
            }
            (filtered, mutated)
        });
        plan.combination_counts = SlotCombinationCounts::try_make(filtered.len(), mutated.len(), plan.slot_count);
        let mut alone = Vec::with_capacity(filtered.len() + mutated.len());
        for (candidate, candidate_alone) in filtered {
            plan.candidates.push(candidate);
            alone.push(candidate_alone);
        }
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
                plan.candidates.push(OptDmgPlanCandidate {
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
        alone.extend(mutated.into_iter().map(|candidate| candidate.alone));
        plan.search_basis = self.internal_with_unrecorded_changes(|sol| {
            sol.make_opt_dmg_search_basis(fit_uid, &plan, &types, &alone, &base)
        });
        // Without the search, every combination has to be tried
        if plan.search_basis.is_none() && plan.combination_counts.is_none() {
            return Err(OptDmgPlanError::TooManyCombinations);
        }
        Ok(plan)
    }
    // Checks a candidate alone, returns nothing if there is no use of it
    fn prefilter_opt_dmg_candidate(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        base: &OptDmgBase,
        types: &mut OptDmgCandidateTypes,
        type_aid: AItemId,
        mutation: Option<UItemMutationRequest>,
    ) -> Option<Prefiltered> {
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
        let alone = (keep && self.internal_validate_fit_fast(fit_uid, &plan.val_options))
            .then(|| self.internal_get_opt_dmg_smooth_stat(fit_uid, plan))
            .filter(|&dps| dps > base.smooth_dps || self.is_opt_dmg_gain_hidden(fit_uid, plan, types, base))
            .map(|dps| self.get_opt_dmg_alone(fit_uid, plan, types, module_uid, rendered_type_aid, dps, base.room));
        self.internal_remove_module(module_uid, RemoveMode::Free);
        alone.map(|alone| Prefiltered {
            state,
            rendered_type_aid,
            alone,
        })
    }
    // Checks if a module, which does not improve the smooth stat, improves the actual one
    fn is_opt_dmg_gain_hidden(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        types: &mut OptDmgCandidateTypes,
        base: &OptDmgBase,
    ) -> bool {
        let is_hidden = plan.is_over_time() && self.internal_get_opt_dmg_stat(fit_uid, plan) > base.dps;
        types.have_hidden_gains |= is_hidden;
        is_hidden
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
