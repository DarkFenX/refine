use super::formula::{Grade, Grades};

/// Grades of modules in slots, for each attribute from the best one to the worst one.
#[derive(Clone)]
pub(super) struct Columns {
    slot_count: usize,
    grades: Vec<Grade>,
}
impl Columns {
    pub(super) fn new(attr_count: usize, slot_count: usize) -> Self {
        Self {
            slot_count,
            grades: vec![0; attr_count * slot_count],
        }
    }
    pub(super) fn from_modules<'a>(
        attr_count: usize,
        slot_count: usize,
        modules: impl Iterator<Item = &'a Grades>,
    ) -> Self {
        let mut columns = Self::new(attr_count, slot_count);
        for grades in modules {
            columns.add_module(grades);
        }
        columns
    }
    #[inline(always)]
    pub(super) fn get(&self, attr: usize) -> &[Grade] {
        &self.grades[attr * self.slot_count..][..self.slot_count]
    }
    pub(super) fn copy_from(&mut self, other: &Self) {
        self.grades.copy_from_slice(&other.grades);
    }
    /// Add grades of one more module. There has to be a slot for it.
    #[inline]
    pub(super) fn add_module(&mut self, grades: &Grades) {
        for (column, &grade) in self.grades.chunks_exact_mut(self.slot_count).zip(grades) {
            add_grade(column, grade);
        }
    }
    /// Set grades of an attribute to those of a set, with passed grades in the remaining slots. The
    /// latter ones should go from the best one to the worst one.
    #[inline]
    pub(super) fn merge(&mut self, set: &Self, attr: usize, grades: &[Grade]) {
        let column = &mut self.grades[attr * self.slot_count..][..self.slot_count];
        let mut set_grades = set.get(attr).iter().copied();
        let mut grades = grades.iter().copied().peekable();
        let mut set_grade = set_grades.next().unwrap_or(0);
        for value in column {
            *value = match grades.next_if(|&grade| grade > set_grade) {
                Some(grade) => grade,
                None => {
                    let value = set_grade;
                    set_grade = set_grades.next().unwrap_or(0);
                    value
                }
            };
        }
    }
}

// Takes the last place, which should be free
#[inline]
fn add_grade(column: &mut [Grade], grade: Grade) {
    if grade == 0 {
        return;
    }
    let mut place = column.len() - 1;
    while place > 0 && column[place - 1] < grade {
        column[place] = column[place - 1];
        place -= 1;
    }
    column[place] = grade;
}
