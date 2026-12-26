use itertools::Itertools;

use super::{OptDmgAlone, OptDmgBase, OptDmgCandidate};
use crate::{
    DetectedItemKind, ModuleState, PValue,
    ad::AItemId,
    api::fit::opt_dmg::{
        candidate_mutated::OptDmgCandidateMutated,
        candidate_unlimited::OptDmgCandidateUnlimited,
        support::{OptDmgItem, OptDmgStat, OptDmgValidation},
    },
    rd::{RItemBase, RState},
    sol::SolCore,
    stats::StatRounding,
    svc::calc::CalcAffectorAttr,
    ud::{UAttrMutationRequest, UFitId, UItemMutationRequest},
};

// Relative difference of the stat which can come from the order of calculations
const VALUE_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-9);

/// Candidates which can be fitted, and what they do alone.
#[derive(Default)]
pub(in crate::api::fit::opt_dmg) struct OptDmgInputs {
    // Unlimited candidates first, then mutated ones
    pub(in crate::api::fit::opt_dmg) candidates: Vec<OptDmgCandidate>,
    pub(super) types: Vec<OptDmgInputType>,
}

impl OptDmgInputs {
    /// Get the candidate of a type which changes damage the most.
    pub(super) fn get_example(&self, type_index: usize) -> &OptDmgCandidate {
        &self.candidates[self.types[type_index].example]
    }
}

/// Type of candidates.
pub(super) struct OptDmgInputType {
    aid: AItemId,
    pub(super) is_rig: bool,
    /// Whether there is a limit on count of its type or group.
    pub(super) is_limited: bool,
    /// What it affects something with.
    pub(super) attrs: Vec<CalcAffectorAttr>,
    example: usize,
    pub(super) candidate_count: usize,
    // What any of candidates does alone
    pub(super) changes_damage_alone: bool,
    pub(super) raises_damage_alone: bool,
    /// Whether it leaves more CPU or powergrid, in whatever way.
    pub(super) gives_fitting: bool,
    /// Whether it changes how much CPU or powergrid is left by something else than its own use.
    pub(super) changes_fitting: bool,
    /// Whether it changes calibration, or count of rig or low slots.
    pub(super) changes_ship_limits: bool,
}

impl SolCore {
    /// Fit should have no candidates.
    pub(in crate::api::fit::opt_dmg) fn measure_opt_dmg_inputs(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        fitting_rounding: StatRounding,
        validation: &OptDmgValidation,
        base: &OptDmgBase,
        budget: PValue,
        candidates_unlimited: &[OptDmgCandidateUnlimited],
        candidates_mutated: &[OptDmgCandidateMutated],
    ) -> OptDmgInputs {
        // The cheapest one if a type was passed several times
        let unlimited = (candidates_unlimited.iter().enumerate())
            .sorted_by_key(|(_, candidate)| candidate.price)
            .unique_by(|(_, candidate)| candidate.type_id)
            .sorted_by_key(|(input_index, _)| *input_index)
            .map(|(input_index, candidate)| (input_index, candidate.type_id, candidate.price, None));
        let mutated = candidates_mutated.iter().enumerate().map(|(input_index, candidate)| {
            let mutation = UItemMutationRequest {
                mutator_type_aid: candidate.mutator_type_id.into_aid(),
                // The first roll of an attribute is used
                attrs: (candidate.rolls.iter())
                    .map(|&(attr_id, roll)| UAttrMutationRequest {
                        attr_aid: attr_id.into_aid(),
                        roll: Some(roll),
                    })
                    .unique_by(|attr| attr.attr_aid)
                    .collect(),
            };
            (input_index, candidate.base_type_id, candidate.price, Some(mutation))
        });
        let mut inputs = OptDmgInputs::default();
        for (input_index, type_id, price, mutation) in unlimited.chain(mutated) {
            let type_aid = type_id.into_aid();
            let Some(r_item_base) = self.get_opt_dmg_r_item_base(type_aid, mutation.as_ref()) else {
                continue;
            };
            let is_rig = match r_item_base.detected_kind {
                // There are no mutated rigs
                Some(DetectedItemKind::Rig) if mutation.is_none() => true,
                Some(DetectedItemKind::ModuleLow) => false,
                _ => continue,
            };
            if price > budget {
                continue;
            }
            let item = OptDmgItem {
                input_index,
                type_aid,
                is_rig,
                state: ModuleState::from_r_state(r_item_base.max_state.min(RState::Online)),
                price,
                mutation,
            };
            let rendered_type_aid = r_item_base.aid;
            self.measure_opt_dmg_input(
                fit_uid,
                stat,
                fitting_rounding,
                validation,
                base,
                &mut inputs,
                rendered_type_aid,
                item,
            );
        }
        inputs
    }
    // Get the type a mutation turns an item into, if there is one. Returns nothing if the current
    // data source has no such type or mutation
    fn get_opt_dmg_r_item_base(
        &self,
        type_aid: AItemId,
        mutation: Option<&UItemMutationRequest>,
    ) -> Option<&RItemBase> {
        let r_data = self.u_data.get_rd();
        let r_item = match mutation {
            Some(mutation) => {
                r_data.get_mutator_by_aid(&mutation.mutator_type_aid)?;
                let entry = (r_data.get_muta_pregen()).get_entry(type_aid, mutation.mutator_type_aid)?;
                &entry.mutated_item
            }
            None => r_data.get_item_by_aid(&type_aid)?,
        };
        Some(&r_item.base)
    }
    fn measure_opt_dmg_input(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        fitting_rounding: StatRounding,
        validation: &OptDmgValidation,
        base: &OptDmgBase,
        inputs: &mut OptDmgInputs,
        type_aid: AItemId,
        item: OptDmgItem,
    ) {
        let Some(item_uid) = self.add_opt_dmg_item(fit_uid, &item) else {
            return;
        };
        if self.is_opt_dmg_fit_allowed(fit_uid, validation) {
            let index = inputs.candidates.len();
            let known_index = inputs.types.iter().position(|input_type| input_type.aid == type_aid);
            let type_index = known_index.unwrap_or_else(|| {
                inputs.types.push(OptDmgInputType {
                    aid: type_aid,
                    is_rig: item.is_rig,
                    is_limited: self.is_opt_dmg_type_limited(&type_aid),
                    attrs: self.svc.get_item_affector_attrs(&self.u_data, item_uid),
                    example: index,
                    candidate_count: 0,
                    changes_damage_alone: false,
                    raises_damage_alone: false,
                    gives_fitting: false,
                    changes_fitting: false,
                    changes_ship_limits: false,
                });
                inputs.types.len() - 1
            });
            let input_type = &mut inputs.types[type_index];
            let alone = self.measure_opt_dmg_alone(fit_uid, stat, fitting_rounding, base, &input_type.attrs, item_uid);
            let get_change = |alone: &OptDmgAlone| (alone.dps - base.smooth_dps).abs();
            if let Some(example) = inputs.candidates.get(input_type.example)
                && get_change(&alone) > get_change(&example.alone)
            {
                input_type.example = index;
            }
            input_type.candidate_count += 1;
            input_type.changes_damage_alone |= is_changed(base.smooth_dps, alone.dps) || alone.has_hidden_gain;
            input_type.raises_damage_alone |= is_raised(base.smooth_dps, alone.dps) || alone.has_hidden_gain;
            input_type.gives_fitting |= alone.gives_fitting();
            input_type.changes_fitting |= alone.changes_fitting();
            input_type.changes_ship_limits |= self.get_opt_dmg_hard_limits(fit_uid) != base.hard_limits;
            inputs.candidates.push(OptDmgCandidate {
                item,
                type_index,
                is_within_count_limits: self.is_opt_dmg_fit_within_count_limits(fit_uid, validation),
                alone,
            });
        }
        self.remove_opt_dmg_item(item_uid);
    }
}

pub(super) fn is_raised(old: PValue, new: PValue) -> bool {
    new > old && is_changed(old, new)
}
pub(super) fn is_changed(old: PValue, new: PValue) -> bool {
    (new - old).abs() > old * VALUE_TOLERANCE
}
