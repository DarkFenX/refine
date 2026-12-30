use std::{cmp::Reverse, sync::Arc};

use itertools::Itertools;

use super::{
    basis::SearchInput,
    columns::Columns,
    formula::{Formula, FormulaAttr, FormulaGroup, Grade, Grades, MAX_ATTRS, add_margin},
    items::{SearchItem, SearchItems, get_search_items},
    stand_in::{StandInRack, StandIns},
};
use crate::{PValue, Value, sol::SolCore, ud::UFitId};

// Relative difference between a formula and the stat which can come from the order of calculations
const SAME_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-10);
// Relative difference from a line, values on which are not measured one by one
const LINE_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-11);
// Relative difference between a part of the stat found in different ways
const PART_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-6);
const SAMPLE_COUNT: usize = 24;
const MAX_FORMULAS: usize = 1024;

/// Formulas which give the same result as the stat.
///
/// Set bonuses change strength of something else, which can be in stacking penalty chains together
/// with modules. That is why there is a formula for every count of modules with set bonuses.
pub(super) struct Formulas {
    // Regular attributes go first, set bonuses are after them
    attr_count: usize,
    set_count: usize,
    slot_count: usize,
    formulas: Vec<Option<Formula>>,
}
impl Formulas {
    /// Get index of the formula for passed counts of modules with each of set bonuses.
    pub(super) fn get_index(&self, set_counts: impl Iterator<Item = usize>) -> usize {
        set_counts.fold(0, |index, count| index * (self.slot_count + 1) + count)
    }
    /// Get formula for an index, which exists for any set of modules.
    pub(super) fn get(&self, index: usize) -> &Formula {
        self.formulas[index].as_ref().unwrap()
    }
    pub(super) fn get_count(&self) -> usize {
        self.formulas.len()
    }
    fn get_set_counts(&self, index: usize) -> Vec<usize> {
        let mut index_left = index;
        let mut set_counts = vec![0; self.set_count];
        for count in set_counts.iter_mut().rev() {
            *count = index_left % (self.slot_count + 1);
            index_left /= self.slot_count + 1;
        }
        set_counts
    }
    pub(super) fn calc(&self, modules: &[&Grades]) -> PValue {
        let set_counts = (self.attr_count..self.attr_count + self.set_count)
            .map(|attr| modules.iter().filter(|grades| grades[attr] > 0).count());
        let formula = self.get(self.get_index(set_counts));
        let columns = Columns::from_modules(self.attr_count, self.slot_count, modules.iter().copied());
        formula.calc(&formula.calc_mults(&columns))
    }
}

impl SolCore {
    /// Returns nothing if candidates do something what formulas do not cover.
    pub(super) fn make_opt_dmg_formulas(
        &mut self,
        fit_uid: UFitId,
        input: &SearchInput,
    ) -> Option<(Arc<SearchItems>, Formulas)> {
        let (stand_ins, mut rack) = self.make_opt_dmg_stand_ins(fit_uid, input)?;
        let result = get_search_items(input, &stand_ins).and_then(|items| {
            let mut prober = Prober {
                sol: self,
                fit_uid,
                input,
                stand_ins: &stand_ins,
                items: &items,
                rack: &mut rack,
            };
            let formulas = prober.make_formulas()?;
            Some((items, formulas))
        });
        self.remove_opt_dmg_stand_ins(rack);
        result
    }
}

/// Measures what modules do to the stat.
pub(super) struct Prober<'a> {
    sol: &'a mut SolCore,
    fit_uid: UFitId,
    input: &'a SearchInput<'a>,
    stand_ins: &'a StandIns,
    pub(super) items: &'a SearchItems,
    rack: &'a mut StandInRack,
}
impl Prober<'_> {
    pub(super) fn calc_dps(&mut self, slots: &[Grades]) -> PValue {
        self.set_grades(slots);
        self.calc_smooth_dps()
    }
    pub(super) fn set_grades(&mut self, slots: &[Grades]) {
        for (slot, grades) in slots.iter().enumerate() {
            for (attr, (values, &grade)) in self.items.values.iter().zip(grades).enumerate() {
                self.set_value(slot, attr, values[usize::from(grade)]);
            }
        }
    }
    pub(super) fn set_value(&mut self, slot: usize, attr: usize, value: Value) {
        self.sol
            .set_opt_dmg_stand_in_value(self.stand_ins, self.rack, slot, attr, value);
    }
    pub(super) fn calc_actual_dps(&mut self) -> PValue {
        self.sol.get_opt_dmg_stat(self.fit_uid, &self.input.plan.stat)
    }
    pub(super) fn calc_smooth_dps(&mut self) -> PValue {
        self.sol.get_opt_dmg_smooth_stat(self.fit_uid, &self.input.plan.stat)
    }
    /// Get what a formula gives for the same modules.
    pub(super) fn calc_formula(&self, formula: &Formula, slots: &[Grades]) -> PValue {
        let columns = Columns::from_modules(self.items.attr_count, slots.len(), slots.iter());
        formula.calc(&formula.calc_mults(&columns))
    }
    pub(super) fn get_best_grade(&self, attr: usize) -> Grade {
        (self.items.values[attr].len() - 1) as Grade
    }
    // Get the best grades of everything but set bonuses
    fn get_best_grades(&self) -> Grades {
        std::array::from_fn(|attr| match attr < self.items.attr_count {
            true => self.get_best_grade(attr),
            false => 0,
        })
    }
    fn make_formulas(&mut self) -> Option<Formulas> {
        let slot_count = self.input.slot_count;
        let attr_count = self.items.attr_count;
        // Set bonuses do not have different strength, and a module has just one of them
        let set_attrs = attr_count..self.items.values.len();
        let get_bonus_count = |grades: &Grades| grades[set_attrs.clone()].iter().filter(|&&grade| grade > 0).count();
        if set_attrs.clone().any(|attr| self.get_best_grade(attr) > 1)
            || self.items.list.iter().any(|item| get_bonus_count(&item.grades) > 1)
        {
            return None;
        }
        let index_count = (slot_count + 1)
            .checked_pow(set_attrs.len() as u32)
            .filter(|&count| count <= MAX_FORMULAS)?;
        let mut samples = self.make_samples();
        let mut formulas = Formulas {
            attr_count,
            set_count: set_attrs.len(),
            slot_count,
            formulas: Vec::with_capacity(index_count),
        };
        for index in 0..index_count {
            let set_counts = formulas.get_set_counts(index);
            // There are not enough modules for that
            if set_counts.iter().sum::<usize>() > slot_count {
                formulas.formulas.push(None);
                continue;
            }
            let base_slots = set_bonuses(&mut samples, attr_count, &set_counts);
            let formula = self.make_formula(&base_slots)?;
            for sample in samples.iter() {
                let dps = self.calc_dps(sample);
                if !is_same(self.calc_formula(&formula, sample), dps) {
                    return None;
                }
                // More modules of a set are never worse
                for (position, _) in set_counts.iter().enumerate().filter(|(_, count)| **count > 0) {
                    let counts = set_counts
                        .iter()
                        .enumerate()
                        .map(|(i, &count)| count - usize::from(i == position));
                    let lower_formula = formulas.get(formulas.get_index(counts));
                    if self.calc_formula(lower_formula, sample) > add_margin(dps) {
                        return None;
                    }
                }
            }
            formulas.formulas.push(Some(formula));
        }
        if !self.are_candidates_same(&formulas) {
            return None;
        }
        if self.input.plan.stat.is_over_time() {
            // Turn formulas of burst damage into ones of damage over time
            for index in 0..index_count {
                let Some(formula) = &formulas.formulas[index] else {
                    continue;
                };
                let base_slots = set_bonuses(&mut samples, attr_count, &formulas.get_set_counts(index));
                let first = (index > 0).then(|| formulas.get(0));
                let formula = self.make_formula_with_steps(formula, first, &base_slots, &samples)?;
                formulas.formulas[index] = Some(formula);
            }
        }
        Some(formulas)
    }
    // Makes various sets of modules to check formulas with. The first one has the best values in
    // every slot
    fn make_samples(&self) -> Vec<Vec<Grades>> {
        let items = &self.items.list;
        // Any sequence does, as long as it is always the same
        let mut state = 1u64;
        let mut get_random_grades = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            &items[(state >> 33) as usize % items.len()].grades
        };
        let mut samples = vec![vec![self.get_best_grades(); self.input.slot_count]];
        for index in 0..SAMPLE_COUNT {
            let sample = (0..self.input.slot_count).map(|_| match index % 2 {
                // Bounds can have any values together, not just those which modules have
                0 => *get_random_grades(),
                _ => std::array::from_fn(|attr| get_random_grades()[attr]),
            });
            samples.push(sample.collect());
        }
        samples
    }
    // Returns nothing if attributes are combined in some other way
    fn make_formula(&mut self, base_slots: &[Grades]) -> Option<Formula> {
        let attr_count = self.items.attr_count;
        let base_dps = self.calc_dps(base_slots);
        // What the best values of attributes add to the stat in all slots
        let mut calc_best_gain = |attrs: &[usize]| {
            let mut slots = base_slots.to_vec();
            for grades in slots.iter_mut() {
                for &attr in attrs {
                    grades[attr] = self.get_best_grade(attr);
                }
            }
            self.calc_dps(&slots) - base_dps
        };
        let gains = (0..attr_count).map(|attr| calc_best_gain(&[attr])).collect_vec();
        // Attributes which multiply the same part of the stat make each other stronger, and it is
        // possible to find the part out of that
        let mut groups: Vec<(Vec<usize>, Option<Value>)> = Vec::new();
        for attr in 0..attr_count {
            let mut parts = Vec::new();
            for (index, (attrs, _)) in groups.iter().enumerate() {
                // One attribute is enough to tell
                let extra_gain = calc_best_gain(&[attrs[0], attr]) - gains[attrs[0]] - gains[attr];
                if extra_gain.abs() > base_dps * SAME_TOLERANCE {
                    parts.push((index, gains[attrs[0]] * gains[attr] / extra_gain));
                }
            }
            match parts.as_slice() {
                [] => groups.push((vec![attr], None)),
                &[(index, part)] => {
                    let (attrs, known_part) = &mut groups[index];
                    if known_part.is_some_and(|known_part| (known_part - part).abs() > part.abs() * PART_TOLERANCE) {
                        return None;
                    }
                    attrs.push(attr);
                    known_part.get_or_insert(part);
                }
                _ => return None,
            }
        }
        let groups = groups
            .into_iter()
            .map(|(attrs, part)| {
                let part = part
                    .or_else(|| Some(self.find_part(base_slots, base_dps, attrs[0])))
                    .filter(|&part| part.is_finite() && part > Value::ZERO)
                    .map(PValue::from_value_unchecked)?;
                let mut attrs = attrs
                    .into_iter()
                    .map(|attr| self.make_formula_attr(base_slots, base_dps, attr, part))
                    .collect::<Option<Vec<_>>>()?;
                // The most important ones go first
                attrs.sort_by_key(|attr| Reverse(attr.get_place_mult(attr.get_best_grade(), 0)));
                Some(FormulaGroup {
                    part,
                    attrs,
                    steps: None,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Formula {
            rest: base_dps - groups.iter().map(|group| group.part).sum::<PValue>(),
            groups,
        })
    }
    // Get stat with values of one attribute in the first slots
    fn calc_attr_dps(&mut self, base_slots: &[Grades], attr: usize, attr_grades: &[Grade]) -> PValue {
        let mut slots = base_slots.to_vec();
        for (grades, &grade) in slots.iter_mut().zip(attr_grades) {
            grades[attr] = grade;
        }
        self.calc_dps(&slots)
    }
    // What the second module adds does not depend on value of the first one, as long as the latter
    // is better. Returns results for the best and the worst first module, with and without the
    // second one. There should be at least 2 slots
    fn calc_pairs(&mut self, base_slots: &[Grades], attr: usize) -> [PValue; 4] {
        let best = self.get_best_grade(attr);
        [vec![best, 1], vec![best], vec![1, 1], vec![1]]
            .map(|attr_grades| self.calc_attr_dps(base_slots, attr, &attr_grades))
    }
    // Finds part of the stat which is multiplied by an attribute
    fn find_part(&mut self, base_slots: &[Grades], base_dps: PValue, attr: usize) -> Value {
        // With a single module it does not matter
        if self.input.slot_count < 2 {
            return base_dps.into_value();
        }
        let [best_pair, best, worst_pair, worst] = self.calc_pairs(base_slots, attr).map(|dps| dps - base_dps);
        // (part + best_pair) / (part + best) = (part + worst_pair) / (part + worst)
        (best * worst_pair - best_pair * worst) / (best_pair + worst - best - worst_pair)
    }
    fn make_formula_attr(
        &mut self,
        base_slots: &[Grades],
        base_dps: PValue,
        attr: usize,
        part: PValue,
    ) -> Option<FormulaAttr> {
        let slot_count = self.input.slot_count;
        let get_mult = |dps: PValue| Value::ONE + (dps - base_dps) / part;
        let mut place_mults = Vec::with_capacity(slot_count);
        for place in 0..slot_count {
            let mut attr_grades = vec![self.get_best_grade(attr); place + 1];
            attr_grades[place] = 0;
            let previous_mult = get_mult(self.calc_attr_dps(base_slots, attr, &attr_grades));
            let values = &self.items.values[attr];
            let mut measure = |grade: usize| {
                attr_grades[place] = grade as Grade;
                get_mult(self.calc_attr_dps(base_slots, attr, &attr_grades)) / previous_mult
            };
            let mut mults = vec![Value::ONE; values.len()];
            let last = mults.len() - 1;
            mults[1] = measure(1);
            mults[last] = measure(last);
            let mut ranges = vec![(1, last)];
            while let Some((low, high)) = ranges.pop() {
                if high - low < 2 {
                    continue;
                }
                let middle = low.midpoint(high);
                mults[middle] = measure(middle);
                match find_line(values, &mults, [low, middle, high]) {
                    Some(line) => {
                        for grade in low + 1..high {
                            mults[grade] = line(values[grade]);
                        }
                    }
                    // Something else is in the same stacking penalty chain, and it takes another
                    // place for better values
                    None => ranges.extend([(low, middle), (middle, high)]),
                }
            }
            place_mults.push(mults);
        }
        // Better values are always better, and even more so in better places
        let are_mults_valid = (0..slot_count).all(|place| {
            (1..place_mults[place].len()).all(|grade| {
                let ratio = place_mults[place][grade] / place_mults[place][grade - 1];
                let next_ratio = match place_mults.get(place + 1) {
                    Some(mults) => mults[grade] / mults[grade - 1],
                    None => Value::ONE,
                };
                ratio.is_finite() && ratio >= next_ratio.max(Value::ONE) - LINE_TOLERANCE
            })
        });
        are_mults_valid.then(|| FormulaAttr {
            attr,
            place_count: slot_count,
            mults: (0..self.items.values[attr].len())
                .flat_map(|grade| place_mults.iter().map(move |mults| mults[grade]))
                .map(PValue::from_finite_value_clamped)
                .collect(),
            is_rate: false,
        })
    }
    // Checks that real modules are the same as stand-ins
    fn are_candidates_same(&mut self, formulas: &Formulas) -> bool {
        let plan = self.input.plan;
        let items = &self.items.list;
        let slot_count = self.input.slot_count;
        // What modules do depends on values which were turned into grades. If nothing about a
        // module has changed, it is known already that those are right
        let are_grades_right = |item: &SearchItem| {
            !self.input.measured_types.contains(&item.type_index) || is_same(formulas.calc(&[&item.grades]), item.dps)
        };
        if !items.iter().all(are_grades_right) {
            return false;
        }
        // Then it is enough to check that effects work in the same way
        let mut examples: Vec<&SearchItem> = Vec::new();
        for item in items.iter() {
            let attrs = &plan.types[item.type_index].attrs;
            if !(examples.iter()).any(|other| plan.types[other.type_index].attrs == *attrs) {
                examples.push(item);
            }
        }
        // Alone, and with something else, since they can be penalized separately
        for other_count in [0, slot_count - 1].into_iter().unique() {
            let mut slots = vec![[0; MAX_ATTRS]; slot_count];
            slots[..other_count].fill(self.get_best_grades());
            self.calc_dps(&slots);
            for example in examples.iter() {
                let item = &plan.candidates[example.index].item;
                let Some(module_uid) = self.sol.add_opt_dmg_item(self.fit_uid, item) else {
                    return false;
                };
                let dps = self.calc_smooth_dps();
                self.sol.remove_opt_dmg_item(module_uid);
                slots[other_count] = example.grades;
                if !is_same(formulas.calc(&slots.iter().collect_vec()), dps) {
                    return false;
                }
            }
        }
        true
    }
}

fn is_same(value: PValue, expected: PValue) -> bool {
    (value - expected).abs() <= expected * SAME_TOLERANCE
}

// Finds a function which goes through all three points, and is either a line or an inverted line
fn find_line(values: &[Value], mults: &[Value], points: [usize; 3]) -> Option<impl Fn(Value) -> Value + use<>> {
    let [low, middle, high] = points.map(|grade| values[grade]);
    [false, true].into_iter().find_map(|is_inverted| {
        let convert = move |value: Value| match is_inverted {
            true => Value::ONE / value,
            false => value,
        };
        let [low_result, middle_result, high_result] = points.map(|grade| convert(mults[grade]));
        let slope = (high_result - low_result) / (high - low);
        let line = move |value: Value| low_result + slope * (value - low);
        let is_same = (line(middle) - middle_result).abs() <= middle_result.abs() * LINE_TOLERANCE;
        is_same.then_some(move |value: Value| convert(line(value)))
    })
}

// Gives set bonuses to as many modules of each sample as needed. Returns modules which have nothing
// else
fn set_bonuses(samples: &mut [Vec<Grades>], attr_count: usize, set_counts: &[usize]) -> Vec<Grades> {
    let mut base_slots = vec![[0; MAX_ATTRS]; samples[0].len()];
    for slots in samples.iter_mut().chain(std::iter::once(&mut base_slots)) {
        for (attr, &count) in (attr_count..).zip(set_counts) {
            for (slot, grades) in slots.iter_mut().enumerate() {
                grades[attr] = Grade::from(slot < count);
            }
        }
    }
    base_slots
}
