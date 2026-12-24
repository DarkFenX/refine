use std::collections::VecDeque;

use itertools::Itertools;

use super::{
    formula::{AttrMults, Formula, FormulaAttr, FormulaGroup, Grades, add_margin},
    formulas::Prober,
};
use crate::{PValue, Value};

// Enough to find all steps when there are not many of them. When there are, they are small
const MAX_POINTS: usize = 768;
const MIN_SPLIT: PValue = PValue::from_finite_f64_clamped(1.0 / (1 << 24) as f64);
// Relative difference which can come from the order of calculations
const RATE_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-9);
// The same, for ratio of 2 small differences
const RATIO_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-6);

/// Damage of a group of weapons over time, as a function of how much faster they shoot.
///
/// Over limited time, weapons make a whole number of shots, so it is a set of steps. Over unlimited
/// time it is a curve, which depends on reloads. Small steps replace it, since weapons of the group
/// can have different ones. It is never lower than the actual damage.
#[derive(Clone)]
pub(super) struct Steps {
    // Slope of the line which replaces steps, when both damage and rate are logarithms
    slope: PValue,
    steps: Vec<Step>,
}

#[derive(Copy, Clone)]
struct Step {
    // Where it starts
    rate: PValue,
    mult: PValue,
    // Offset of a line which goes through the start of the step
    offset: Value,
}

impl Steps {
    // Points are rate and damage. Between points, damage is as high as in the next one
    fn new(points: &[(PValue, PValue)], decent_rate: PValue) -> Self {
        let mut steps = vec![Step {
            rate: points[0].0,
            mult: points[0].1,
            offset: Value::ZERO,
        }];
        for (&(rate, _), &(_, mult)) in points.iter().tuple_windows() {
            if mult > steps.last().unwrap().mult {
                steps.push(Step {
                    rate,
                    mult,
                    offset: Value::ZERO,
                });
            }
        }
        let slope = get_slope(&steps, decent_rate);
        for step in steps.iter_mut() {
            step.offset = step.mult.ln() - step.rate.ln() * slope;
        }
        Self { slope, steps }
    }
    fn get_count(&self, rate: PValue) -> usize {
        self.steps
            .partition_point(|step| step.rate <= rate * (PValue::ONE + RATE_TOLERANCE))
            .max(1)
    }
    pub(super) fn get_mult(&self, rate: PValue) -> PValue {
        self.steps[self.get_count(rate) - 1].mult
    }
    /// Get offset of the line which is not lower than steps up to the highest rate. Steps which are
    /// lower than needed do not matter. Returns nothing if there are no other ones.
    pub(super) fn get_offset(&self, highest_rate: PValue, lowest_mult: Value) -> Option<Value> {
        self.steps[..self.get_count(highest_rate)]
            .iter()
            .rev()
            .take_while(|step| step.mult.into_value() >= lowest_mult)
            .map(|step| step.offset)
            .max()
    }
}

// Get average slope of steps up to the one where a decent set is. Any slope is right, but if it is
// too low, faster weapons seem to cost nothing. It can be like that at a single step, or after the
// last one, that is why it is the average
fn get_slope(steps: &[Step], decent_rate: PValue) -> PValue {
    // The first step has no gain, and the second one can start right after it
    let Some(first) = steps.get(1) else {
        return PValue::ZERO;
    };
    let decent = steps.iter().rfind(|step| step.rate <= decent_rate).unwrap_or(first);
    match decent.rate > first.rate {
        true => {
            let slope = (decent.mult / first.mult).ln() / (decent.rate / first.rate).ln();
            PValue::from_finite_value_clamped(slope).min(PValue::ONE)
        }
        false => PValue::ONE,
    }
}

// Get points after the start. Ranges are split in halves for as long as there is a step inside
fn find_points(start: (PValue, PValue), mut calc: impl FnMut(PValue) -> (PValue, PValue)) -> Vec<(PValue, PValue)> {
    let end = calc(PValue::ONE);
    let mut points = vec![(PValue::ONE, end)];
    let mut ranges = VecDeque::from([((PValue::ZERO, start), (PValue::ONE, end), PValue::ONE)]);
    while let Some((low, high, length)) = ranges.pop_front() {
        if low.1.1 == high.1.1 || length <= MIN_SPLIT || points.len() >= MAX_POINTS {
            continue;
        }
        let length = length * PValue::from_finite_f64_clamped(0.5);
        let share = low.0 + length;
        let middle = (share, calc(share));
        points.push(middle);
        ranges.extend([(low, middle, length), (middle, high, length)]);
    }
    points.sort_by_key(|(share, _)| *share);
    points.into_iter().map(|(_, point)| point).collect()
}

impl FormulaGroup {
    /// Get what attributes of the group multiply damage of a shot, and rate by.
    pub(super) fn split_mults(&self, mults: &AttrMults) -> (PValue, PValue) {
        self.attrs
            .iter()
            .fold((PValue::ONE, PValue::ONE), |(damage, rate), attr| match attr.is_rate {
                true => (damage, rate * mults[attr.attr]),
                false => (damage * mults[attr.attr], rate),
            })
    }
    pub(super) fn get_rate_mult(&self, rate: PValue) -> PValue {
        match &self.steps {
            Some(steps) => steps.get_mult(rate),
            None => rate,
        }
    }
    /// Get slope of the line which replaces what an attribute does, when both are logarithms.
    pub(super) fn get_slope(&self, attr: &FormulaAttr) -> PValue {
        match &self.steps {
            Some(steps) if attr.is_rate => steps.slope,
            _ => PValue::ONE,
        }
    }
}

impl Prober<'_> {
    /// Make a formula of what damage over time can be at most, out of the one for burst damage.
    ///
    /// Steps are the same regardless of set bonuses, so they are taken from another formula if
    /// there is one. Returns nothing if it does not work.
    pub(super) fn make_formula_with_steps(
        &mut self,
        smooth: &Formula,
        other: Option<&Formula>,
        base_slots: &[Grades],
        samples: &[Vec<Grades>],
    ) -> Option<Formula> {
        let get_attrs = |group: &FormulaGroup| group.attrs.iter().map(|attr| attr.attr).sorted().collect_vec();
        if let Some(other) = other
            && !(other.groups.iter().map(get_attrs)).eq(smooth.groups.iter().map(get_attrs))
        {
            return None;
        }
        let smooth_base = self.calc_dps(base_slots);
        let base = self.calc_actual_dps();
        let mut formula = Formula {
            rest: base.into_value(),
            groups: Vec::with_capacity(smooth.groups.len()),
        };
        for (index, smooth_group) in smooth.groups.iter().enumerate() {
            let mut attrs = smooth_group.attrs.clone();
            // Damage of a shot changes both stats in the same way
            let mut ratio: Option<PValue> = None;
            for attr in attrs.iter_mut() {
                let ratios = [1.0, 2.0, 3.0].map(|third| {
                    let share = PValue::from_finite_f64_clamped(third / 3.0);
                    let (smooth_dps, dps) = self.calc_both_dps(base_slots, attr.attr, share, &[]);
                    (dps - base) / (smooth_dps - smooth_base)
                });
                attr.is_rate = !ratios
                    .iter()
                    .all(|ratio| ratio.is_finite() && *ratio > Value::ZERO && is_same_ratio(*ratio, ratios[0]));
                if !attr.is_rate {
                    let attr_ratio = PValue::from_value_unchecked(ratios[2]);
                    if !is_same_ratio(ratios[2], ratio.get_or_insert(attr_ratio).into_value()) {
                        return None;
                    }
                }
            }
            // If there is nothing which changes damage of a shot, it can be anything
            let ratio = ratio.unwrap_or(PValue::ONE);
            let steps = match other {
                Some(other) => other.groups[index].steps.clone(),
                None => Some(self.measure_steps(&attrs, base_slots, smooth_group.part, ratio)?),
            };
            let part = smooth_group.part * ratio;
            formula.rest -= part;
            formula.groups.push(FormulaGroup { part, attrs, steps });
        }
        let are_samples_right = samples.iter().all(|sample| {
            self.calc_dps(sample);
            self.calc_actual_dps() <= add_margin(self.calc_formula(&formula, sample))
        });
        are_samples_right.then_some(formula)
    }
    // Ratio is how much higher the part of actual stat is than the one of the smooth stat. Returns
    // nothing if faster weapons can deal less damage
    fn measure_steps(
        &mut self,
        attrs: &[FormulaAttr],
        base_slots: &[Grades],
        smooth_part: PValue,
        ratio: PValue,
    ) -> Option<Steps> {
        let smooth_base = self.calc_dps(base_slots);
        let base = self.calc_actual_dps();
        let rate_attrs = attrs.iter().filter(|attr| attr.is_rate).collect_vec();
        let mut points = vec![(PValue::ONE, PValue::ONE)];
        let mut best_attrs = Vec::new();
        for attr in rate_attrs.iter() {
            let start = *points.last().unwrap();
            points.extend(find_points(start, |share| {
                let (smooth_dps, dps) = self.calc_both_dps(base_slots, attr.attr, share, &best_attrs);
                let rate = Value::ONE + (smooth_dps - smooth_base) / smooth_part;
                let mult = Value::ONE + (dps - base) / (smooth_part * ratio);
                (
                    PValue::from_finite_value_clamped(rate),
                    PValue::from_finite_value_clamped(mult),
                )
            }));
            best_attrs.push(attr.attr);
        }
        if (points.iter().tuple_windows()).any(|(a, b)| a.0 > b.0 || a.1 > add_margin(b.1)) {
            return None;
        }
        let decent_rate = (rate_attrs.iter())
            .flat_map(|attr| {
                (0..attr.place_count.div_ceil(2)).map(|place| attr.get_place_mult(attr.get_best_grade(), place))
            })
            .fold(PValue::ONE, |rate, mult| rate * mult);
        Some(Steps::new(&points, decent_rate))
    }
    // Get smooth and actual stat when an attribute has a value between the neutral and the best one
    // in all slots, and some others have the best one
    fn calc_both_dps(
        &mut self,
        base_slots: &[Grades],
        attr: usize,
        share: PValue,
        best_attrs: &[usize],
    ) -> (PValue, PValue) {
        let mut slots = base_slots.to_vec();
        for grades in slots.iter_mut() {
            for &best_attr in best_attrs {
                grades[best_attr] = self.get_best_grade(best_attr);
            }
        }
        self.set_grades(&slots);
        let values = &self.items.values[attr];
        let (neutral, best) = (values[0], values[values.len() - 1]);
        for slot in 0..slots.len() {
            self.set_value(slot, attr, neutral + (best - neutral) * share);
        }
        (self.calc_smooth_dps(), self.calc_actual_dps())
    }
}

fn is_same_ratio(ratio: Value, other: Value) -> bool {
    (ratio - other).abs() <= other.abs() * RATIO_TOLERANCE
}
