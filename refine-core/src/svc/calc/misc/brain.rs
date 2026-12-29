use smallvec::SmallVec;

use crate::{
    Value,
    ad::AItemId,
    svc::calc::{AffecteeFilter, CalcOp},
    ud::UItemId,
};

/// Modifications which come from FC's brain-in-the-box imitation, i.e. skills and implants.
///
/// There are a few of niche scenarios where BitB processing affects attributes. To check those out,
/// see tests in attr_calc/similar_modifiers.
pub(in crate::svc::calc) struct Brain {
    combos: SmallVec<BrainCombo, 4>,
    // Sources of all the combinations, with index of a combination they belong to
    sources: SmallVec<(usize, BrainSource), 6>,
}
impl Brain {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            combos: SmallVec::new(),
            sources: SmallVec::new(),
        }
    }
    // Query methods
    pub(in crate::svc::calc) fn iter_applied(&self) -> impl Iterator<Item = &BrainCombo> {
        self.combos
            .iter()
            .enumerate()
            .filter_map(|(index, combo)| match self.is_applied(*index) {
                true => Some(combo),
                false => None,
            })
    }
    pub(in crate::svc::calc) fn is_applied(&self, index: usize) -> bool {
        let combo = &self.combos[index];
        !self.combos[..index]
            .iter()
            .enumerate()
            .any(|(other_index, other_combo)| {
                combo.op == other_combo.op && combo.val == other_combo.val && self.has_same_sources(index, other_index)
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
            .filter(move |(combo_index, _)| *combo_index == index)
            .map(|(_, source)| *source)
    }
    // Modification methods
    /// Returns index of the combination the modification became a part of.
    pub(in crate::svc::calc) fn add(
        &mut self,
        source: BrainSource,
        affectee_filter: AffecteeFilter,
        op: CalcOp,
        val: Value,
    ) -> usize {
        let index = match self
            .combos
            .iter()
            .position(|combo| combo.op == op && combo.affectee_filter == affectee_filter)
        {
            Some(index) if let Some(combined_val) = try_combine(op, self.combos[index].val, val) => {
                self.combos[index].val = combined_val;
                index
            }
            _ => {
                self.combos.push(BrainCombo {
                    affectee_filter,
                    op,
                    val,
                });
                self.combos.len() - 1
            }
        };
        self.sources.push((index, source));
        index
    }
}

pub(in crate::svc::calc) struct BrainCombo {
    affectee_filter: AffecteeFilter,
    pub(in crate::svc::calc) op: CalcOp,
    pub(in crate::svc::calc) val: Value,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::calc) enum BrainSource {
    Implant(UItemId),
    Skill(AItemId),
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
