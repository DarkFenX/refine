use super::{columns::Columns, steps::Steps};
use crate::{PValue, Value};

/// Attributes the stat depends on, of all types of modules.
pub(super) const MAX_ATTRS: usize = 16;
// What a set can give at most is higher by that, since the order of calculations changes last
// digits
const MARGIN: PValue = PValue::from_finite_f64_clamped(1e-9);

/// Value of an attribute, as its position among all different values candidates have. The higher it
/// is, the better is the value. It is 0 if a module does not have the attribute.
pub(super) type Grade = u16;

/// Grades of all attributes of a module.
pub(super) type Grades = [Grade; MAX_ATTRS];

/// What each of attributes multiplies its part of the stat by.
pub(super) type AttrMults = [PValue; MAX_ATTRS];

/// The stat, as a function of attributes of modules in slots.
///
/// It is a sum of parts, which are damage of weapons of the same kind, and of what modules do not
/// change. Each attribute multiplies one of parts. All the numbers are measured with the stat.
pub(super) struct Formula {
    // Can be a bit lower than 0, since it is what is left
    pub(super) rest: Value,
    pub(super) groups: Vec<FormulaGroup>,
}
impl Formula {
    /// Get the stat. For damage over time, it can be a bit higher.
    #[inline]
    pub(super) fn calc(&self, mults: &AttrMults) -> PValue {
        let mut dps = self.rest;
        for group in self.groups.iter() {
            let (damage, rate) = group.split_mults(mults);
            dps += group.part * damage * group.get_rate_mult(rate);
        }
        PValue::from_finite_value_clamped(dps)
    }
    pub(super) fn calc_mults(&self, columns: &Columns) -> AttrMults {
        let mut mults = [PValue::ONE; MAX_ATTRS];
        for attr in self.iter_attrs() {
            mults[attr.attr] = attr.calc_mult(columns.get(attr.attr));
        }
        mults
    }
    pub(super) fn iter_attrs(&self) -> impl Iterator<Item = &FormulaAttr> {
        self.groups.iter().flat_map(|group| &group.attrs)
    }
}

pub(super) fn add_margin(dps: PValue) -> PValue {
    dps * (PValue::ONE + MARGIN)
}

/// Part of the stat, and attributes which multiply it.
pub(super) struct FormulaGroup {
    pub(super) part: PValue,
    pub(super) attrs: Vec<FormulaAttr>,
    /// Only for damage over time.
    pub(super) steps: Option<Steps>,
}

/// How an attribute of modules multiplies its part of the stat.
///
/// Modules go from the best value to the worst one, and each of them multiplies the result by a
/// number which depends on its value and its place.
#[derive(Clone)]
pub(super) struct FormulaAttr {
    pub(super) attr: usize,
    pub(super) place_count: usize,
    // [grade][place]
    pub(super) mults: Vec<PValue>,
    /// Whether it makes weapons faster, known only for damage over time.
    pub(super) is_rate: bool,
}
impl FormulaAttr {
    pub(super) fn get_best_grade(&self) -> Grade {
        (self.mults.len() / self.place_count - 1) as Grade
    }
    #[inline]
    pub(super) fn get_place_mult(&self, grade: Grade, place: usize) -> PValue {
        self.mults[usize::from(grade) * self.place_count + place]
    }
    #[inline]
    pub(super) fn calc_mult(&self, grades: &[Grade]) -> PValue {
        grades
            .iter()
            .enumerate()
            .take_while(|&(_, &grade)| grade > 0)
            .fold(PValue::ONE, |mult, (place, &grade)| {
                mult * self.get_place_mult(grade, place)
            })
    }
}
