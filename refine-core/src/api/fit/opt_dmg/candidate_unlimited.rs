use crate::{ItemTypeId, PValue};

/// Non-mutated module with unlimited availability.
#[derive(Copy, Clone)]
pub struct OptDmgCandidateUnlimited {
    pub type_id: ItemTypeId,
    pub price: PValue,
}
