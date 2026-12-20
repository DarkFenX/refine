use crate::{ItemTypeId, PValue};

/// Best combination found: module types to put into the free slots, their total price and the stat
/// value.
#[derive(Clone)]
pub struct OptDmgResult {
    pub type_ids: Vec<ItemTypeId>,
    pub price: PValue,
    pub dps: PValue,
    // Position of the combination in the plan, picks one of equal results
    pub(super) combination_index: u64,
}
impl OptDmgResult {
    /// Tells if this result beats another one: higher stat value, then lower price, then lower
    /// combination index.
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
