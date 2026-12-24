use std::sync::Arc;

use itertools::Itertools;

use super::OptDmgFitted;
use crate::{
    PValue,
    api::fit::opt_dmg::{
        error::OptDmgError,
        measure::{OptDmgCandidate, OptDmgRole},
        plan::OptDmgPlan,
        search::SearchCandidates,
    },
    sol::SolCore,
    ud::UFitId,
};

// It takes at least about a millisecond to process a set
pub(in crate::api::fit::opt_dmg) const MAX_SETS: usize = 50_000;

/// Candidates which are fitted for the whole search among the rest of them.
#[derive(Clone, Default)]
pub(in crate::api::fit::opt_dmg) struct OptDmgSet {
    pub(in crate::api::fit::opt_dmg) indexes: Vec<usize>,
    /// Candidates which give CPU or powergrid, but also change damage together with the set, so
    /// they are a part of it if there are any. Not there until it is found out.
    pub(in crate::api::fit::opt_dmg) related_fitting: Option<Vec<usize>>,
    /// What is left for the search, if some of modules it does not support are a part of the set.
    pub(in crate::api::fit::opt_dmg) candidates: Option<Arc<SearchCandidates>>,
}

/// What to do after visiting a set.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::api::fit::opt_dmg) enum Visit {
    /// Try to add more to it.
    Extend,
    Skip,
    Stop,
}

impl SolCore {
    /// List sets of fixed candidates which can be fitted, the most promising ones first.
    pub(in crate::api::fit::opt_dmg) fn list_opt_dmg_sets(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
    ) -> Result<Vec<OptDmgSet>, OptDmgError> {
        // What changes hard limits goes first, since the rest might not fit without it. Then
        // modules
        let options = plan
            .iter_indexes(OptDmgRole::Fixed)
            .sorted_by_key(|&index| {
                (
                    !plan.get_type(index).changes_hard_limits,
                    plan.candidates[index].item.is_rig,
                )
            })
            .collect_vec();
        let typical = get_typical_module(plan);
        let mut fitted = OptDmgFitted::default();
        let mut sets = vec![(self.calc_opt_dmg_typical_dps(fit_uid, plan, typical), Vec::new())];
        let is_done = self.extend_opt_dmg_set(
            fit_uid,
            plan,
            &mut fitted,
            &mut Vec::new(),
            &options,
            &mut |sol, indexes| {
                sets.push((sol.calc_opt_dmg_typical_dps(fit_uid, plan, typical), indexes.to_vec()));
                match sets.len() <= MAX_SETS {
                    true => Visit::Extend,
                    false => Visit::Stop,
                }
            },
        );
        self.set_opt_dmg_fitted(fit_uid, &plan.candidates, &mut fitted, std::iter::empty());
        if !is_done {
            return Err(OptDmgError::TooManyCombinations);
        }
        sets.sort_by_key(|(dps, _)| std::cmp::Reverse(*dps));
        Ok(sets
            .into_iter()
            .map(|(_, indexes)| OptDmgSet {
                indexes,
                ..Default::default()
            })
            .collect())
    }
    // Fixed candidates and free modules can be worth less together because of stacking penalties,
    // so it is better to compare sets when there is something in the rest of slots
    fn calc_opt_dmg_typical_dps(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        typical: Option<&OptDmgCandidate>,
    ) -> PValue {
        let module_uids = (0..self.get_opt_dmg_slot_count(fit_uid))
            .map_while(|_| self.add_opt_dmg_item(fit_uid, &typical?.item))
            .collect_vec();
        let dps = self.get_opt_dmg_smooth_stat(fit_uid, &plan.stat);
        for module_uid in module_uids {
            self.remove_opt_dmg_item(module_uid);
        }
        dps
    }
    /// Go through all ways to add at least one of options to the set, the ones which can be fitted
    /// and bought. New sets are passed to the closure.
    ///
    /// Returns false if the closure stopped it.
    pub(in crate::api::fit::opt_dmg) fn extend_opt_dmg_set(
        &mut self,
        fit_uid: UFitId,
        plan: &OptDmgPlan,
        fitted: &mut OptDmgFitted,
        set: &mut Vec<usize>,
        options: &[usize],
        visit: &mut impl FnMut(&mut Self, &[usize]) -> Visit,
    ) -> bool {
        for (position, &index) in options.iter().enumerate() {
            set.push(index);
            // More items do not help if there is no place for these ones
            let is_valid = plan.is_within_budget(plan.get_price(set))
                && self.set_opt_dmg_fitted(fit_uid, &plan.candidates, fitted, set.iter().copied())
                && self.is_opt_dmg_fit_within_hard_limits(fit_uid, &plan.validation);
            let visit_result = match is_valid {
                true => visit(self, set),
                false => Visit::Skip,
            };
            let next_position = position + usize::from(!plan.candidates[index].item.is_unlimited());
            let is_done = match visit_result {
                Visit::Extend => self.extend_opt_dmg_set(fit_uid, plan, fitted, set, &options[next_position..], visit),
                Visit::Skip => true,
                Visit::Stop => false,
            };
            if !is_done {
                return false;
            }
            set.pop();
        }
        true
    }
}

// Get the strongest module which can be bought for all slots
fn get_typical_module(plan: &OptDmgPlan) -> Option<&OptDmgCandidate> {
    let limit = plan.budget / PValue::from_usize(plan.slot_count.max(1));
    (plan.free.list.iter().map(|free| &plan.candidates[free.index]))
        .filter(|candidate| candidate.item.price <= limit)
        .max_by_key(|candidate| candidate.alone.dps)
}
