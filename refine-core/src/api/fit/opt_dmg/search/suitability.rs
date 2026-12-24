use std::cmp::Reverse;

use itertools::Itertools;

use super::{SearchCandidates, SearchInput};
use crate::{sol::SolCore, ud::UFitId};

impl SolCore {
    /// Get candidates which are suitable for the search together. Either all candidates of a type
    /// are there, or none of them.
    ///
    /// All candidates together should not be suitable.
    pub(in crate::api::fit::opt_dmg) fn find_opt_dmg_suitable(
        &mut self,
        fit_uid: UFitId,
        input: &SearchInput,
    ) -> SearchCandidates {
        let mut left = get_types(input);
        let mut suitable: Vec<usize> = Vec::new();
        while !self.are_opt_dmg_types_suitable(fit_uid, input, &[&suitable, &left]) {
            // Find the first type which breaks what goes before it
            let (mut low, mut high) = (0, left.len());
            while high - low > 1 {
                let middle = low.midpoint(high);
                match self.are_opt_dmg_types_suitable(fit_uid, input, &[&suitable, &left[..middle]]) {
                    true => low = middle,
                    false => high = middle,
                }
            }
            suitable.extend(left.drain(..low));
            left.remove(0);
        }
        filter_types(input, &[&suitable, &left])
    }
    fn are_opt_dmg_types_suitable(&mut self, fit_uid: UFitId, input: &SearchInput, types: &[&[usize]; 2]) -> bool {
        let candidates = filter_types(input, types);
        let input = SearchInput {
            candidates: &candidates,
            ..*input
        };
        candidates.list.is_empty() || self.make_opt_dmg_search_basis(fit_uid, &input).is_some()
    }
}

fn filter_types(input: &SearchInput, types: &[&[usize]; 2]) -> SearchCandidates {
    let is_needed = |index: usize| {
        let type_index = input.plan.candidates[index].type_index;
        types.iter().any(|types| types.contains(&type_index))
    };
    let list = input.candidates.list.iter();
    SearchCandidates::new(list.filter(|candidate| is_needed(candidate.index)).cloned().collect())
}

// Every candidate which is left out of the search multiplies count of sets, so it is better to
// leave out types with fewer of them. Something unusual is likely to be done by few candidates, so
// those which do what others do go first
fn get_types(input: &SearchInput) -> Vec<usize> {
    let types = &input.plan.types;
    let candidates = input.candidates.list.iter();
    let type_counts = candidates
        .map(|candidate| input.plan.candidates[candidate.index].type_index)
        .counts();
    let get_effect_count = |type_index: usize| -> usize {
        (type_counts.iter())
            .filter(|&(&other_index, _)| types[other_index].attrs == types[type_index].attrs)
            .map(|(_, count)| count)
            .sum()
    };
    (type_counts.keys().copied())
        .sorted_by_key(|&type_index| {
            let counts = (get_effect_count(type_index), type_counts[&type_index]);
            (Reverse(counts), type_index)
        })
        .collect()
}
