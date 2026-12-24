use smallvec::SmallVec;

use super::{
    formula::Grade,
    space::{Room, SearchSpace},
};
use crate::Value;

/// The best grades which modules in the remaining slots could have, for each attribute on its own.
///
/// N-th best grade of an attribute is no better than what n different candidates, which can be
/// bought and fitted together, can have.
pub(super) struct Limits {
    // [attribute], from the best one to the worst one
    grades: Vec<SmallVec<[Grade; 8]>>,
}
impl Limits {
    pub(super) fn new(attr_count: usize) -> Self {
        Self {
            grades: vec![SmallVec::new(); attr_count],
        }
    }
    pub(super) fn get(&self, attr: usize) -> &[Grade] {
        &self.grades[attr]
    }
    /// Find limits for counts of modules of each kind, for items from the position on. Returns
    /// false if there is no way to fit that many modules.
    pub(super) fn set(&mut self, space: &SearchSpace, left: &[usize], from: usize, room: Room) -> bool {
        // What is left for one kind when the rest of modules need as little as possible
        let mut spare: SmallVec<[Value; 3]> = SmallVec::new();
        for (index, constraint) in space.get_constraints().iter().enumerate() {
            let mut constraint_spare = constraint.get_room(room);
            for (kind, count) in iter_used_kinds(left) {
                match space.get_lowest_needs(kind, index, from).get(count) {
                    Some(&lowest_need) => constraint_spare -= lowest_need,
                    None => return false,
                }
            }
            if constraint_spare < Value::ZERO {
                return false;
            }
            spare.push(constraint_spare);
        }
        for grades in self.grades.iter_mut() {
            grades.clear();
        }
        for (kind, count) in iter_used_kinds(left) {
            for (attr_index, &attr) in space.kinds[kind].attrs.iter().enumerate() {
                for rank in 0..count {
                    let grade = (0..spare.len())
                        .map(|constraint| {
                            let needs = space.get_lowest_needs(kind, constraint, from);
                            let rank_room = spare[constraint] + needs[count] - needs[count - rank - 1];
                            space.get_rank_grade(kind, constraint, attr_index, rank, from, rank_room)
                        })
                        .min()
                        .unwrap_or(0);
                    // There is nothing at next ranks
                    if grade == 0 {
                        break;
                    }
                    add_sorted(&mut self.grades[attr], grade);
                }
            }
        }
        true
    }
}

fn iter_used_kinds(left: &[usize]) -> impl Iterator<Item = (usize, usize)> {
    left.iter().copied().enumerate().filter(|&(_, count)| count > 0)
}

fn add_sorted(grades: &mut SmallVec<[Grade; 8]>, grade: Grade) {
    let mut index = grades.len();
    grades.push(grade);
    while index > 0 && grades[index - 1] < grade {
        grades[index] = grades[index - 1];
        index -= 1;
    }
    grades[index] = grade;
}
