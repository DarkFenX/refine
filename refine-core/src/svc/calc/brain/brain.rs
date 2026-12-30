use itertools::{Itertools, iproduct};
use smallvec::SmallVec;

use crate::{
    PValue, Value,
    svc::calc::{AffecteeFilter, BrainSource, CalcOp},
    util::get_permutations,
};

// Real combinations have up to 3 sources, so it can be reached only with custom data
const PERMUTATION_LIMIT: usize = 120;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Brain
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Modifications which come from imitation of FC's brain-in-the-box, i.e. bundled up skills and
/// implants with their precalculated modifiers.
///
/// There are a few niche scenarios where BitB processing affects attributes. To check those out,
/// see tests in attr_calc/similar_modifiers.
pub(in crate::svc::calc) struct Brain {
    modifications: SmallVec<BrainModification, 4>,
    // Sources of all the modifications, with index of a modification they belong to
    sources: SmallVec<(usize, BrainSource), 6>,
}
impl Brain {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            modifications: SmallVec::new(),
            sources: SmallVec::new(),
        }
    }
    // Query methods
    pub(in crate::svc::calc) fn iter_applied(&self) -> impl Iterator<Item = &BrainModification> {
        self.modifications
            .iter()
            .enumerate()
            .filter_map(|(index, modification)| match self.is_applied(index) {
                true => Some(modification),
                false => None,
            })
    }
    pub(in crate::svc::calc) fn is_applied(&self, index: usize) -> bool {
        let modification = &self.modifications[index];
        !self.modifications[..index]
            .iter()
            .enumerate()
            .any(|(other_index, other_modification)| {
                modification.op == other_modification.op
                    // Sources can be combined in different order, and give different float errors
                    && modification
                        .val
                        .approx_eq(other_modification.val, PValue::FLOAT_TOLERANCE, PValue::FLOAT_TOLERANCE)
                    && self.has_same_sources(index, other_index)
            })
    }
    fn has_same_sources(&self, index1: usize, index2: usize) -> bool {
        let count = |index: usize, source: BrainSource| self.iter_sources(index).filter(|v| *v == source).count();
        self.iter_sources(index1).count() == self.iter_sources(index2).count()
            && self
                .iter_sources(index1)
                .all(|source| count(index1, source) == count(index2, source))
    }
    fn iter_sources(&self, index: usize) -> impl Iterator<Item = BrainSource> {
        (self.sources.iter())
            .filter(move |(modification_index, _)| *modification_index == index)
            .map(|(_, source)| *source)
    }
    // Modification methods
    /// Returns index of the modification the added one became a part of.
    pub(in crate::svc::calc) fn add(
        &mut self,
        source: BrainSource,
        affectee_filter: AffecteeFilter,
        op: CalcOp,
        val: Value,
    ) -> usize {
        let index = match self
            .modifications
            .iter()
            .position(|modification| modification.op == op && modification.affectee_filter == affectee_filter)
        {
            Some(index) if let Some(combined_val) = try_combine(op, self.modifications[index].val, val) => {
                self.modifications[index].val = combined_val;
                index
            }
            _ => {
                self.modifications.push(BrainModification {
                    affectee_filter,
                    op,
                    val,
                });
                self.modifications.len() - 1
            }
        };
        self.sources.push((index, source));
        index
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Auxiliary entities
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Everything skills and implants do to an attribute via the same operator and affectee filter.
pub(in crate::svc::calc) struct BrainModification {
    pub(super) affectee_filter: AffecteeFilter,
    pub(in crate::svc::calc) op: CalcOp,
    pub(in crate::svc::calc) val: Value,
}

// An attempt to replicate EVE's operation order & float errors
fn try_combine(op: CalcOp, val1: Value, val2: Value) -> Option<Value> {
    match op {
        // Assignments - the best one is picked later
        CalcOp::L1PreAssign | CalcOp::L1PostAssign => None,
        // Additions
        CalcOp::L1Add | CalcOp::L1Sub | CalcOp::L2Add => Some(val1 + val2),
        // Multipliers
        CalcOp::L1PreMul
        | CalcOp::L1PreDiv
        | CalcOp::L1PostMul
        | CalcOp::L1PostMulImmune
        | CalcOp::L1PostDiv
        | CalcOp::L2Mul => Some(val1 * val2),
        // Percents
        CalcOp::L1PostPerc | CalcOp::L1PostPercImmune => {
            Some(val1.perc_change_to_mult() * val2.perc_change_to_mult() * Value::HUNDRED - Value::HUNDRED)
        }
    }
}

/// Get all the values a modification can have, depending on order its sources are combined in.
///
/// Skills always go before implants. Order of implants is not reliable, so all the permutations are
/// considered to be possible. Returns nothing if there are too many of them.
pub(in crate::svc::calc) fn get_possible_brain_vals(
    op: CalcOp,
    sources: &[(BrainSource, Value)],
) -> Option<Vec<Value>> {
    let (skills, implants): (Vec<_>, Vec<_>) = sources
        .iter()
        .partition(|(source, _)| matches!(source, BrainSource::Skill(..)));
    let get_val_permutations = |sources: Vec<&(BrainSource, Value)>| {
        let vals = sources.into_iter().map(|(_, val)| *val).collect_vec();
        get_permutations(&vals, PERMUTATION_LIMIT)
    };
    let mut possible_vals = Vec::new();
    for (skill_vals, implant_vals) in iproduct!(get_val_permutations(skills)?, get_val_permutations(implants)?) {
        let mut vals = skill_vals.into_iter().chain(implant_vals);
        let first_val = vals.next()?;
        let val = vals.try_fold(first_val, |val, other_val| try_combine(op, val, other_val))?;
        if !possible_vals.contains(&val) {
            possible_vals.push(val);
        }
    }
    Some(possible_vals)
}
