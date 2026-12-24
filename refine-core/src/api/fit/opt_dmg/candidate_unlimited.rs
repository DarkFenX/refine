use crate::{ItemTypeId, PValue};

/// Rig or non-mutated module with unlimited availability.
#[derive(Copy, Clone)]
pub struct OptDmgCandidateUnlimited {
    pub type_id: ItemTypeId,
    pub price: PValue,
}
