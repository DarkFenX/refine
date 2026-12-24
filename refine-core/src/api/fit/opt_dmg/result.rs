use crate::{ItemTypeId, PValue};

/// Best combination found.
#[derive(Clone)]
pub struct OptDmgResult {
    pub unlimited_type_ids: Vec<ItemTypeId>,
    /// Mutated modules, as indexes in the list of mutated candidates passed by the caller.
    pub mutated_indexes: Vec<usize>,
    pub price: PValue,
    pub dps: PValue,
    // Position of the combination in the plan, picks one of equal results
    pub(super) combination_index: u64,
}
impl OptDmgResult {
    pub fn is_better_than(&self, other: &Self) -> bool {
        match self.dps.cmp(&other.dps) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => match self.price.cmp(&other.price) {
                std::cmp::Ordering::Less => true,
                std::cmp::Ordering::Greater => false,
                std::cmp::Ordering::Equal => self.combination_index < other.combination_index,
            },
        }
    }
}
