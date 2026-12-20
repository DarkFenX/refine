use crate::{ItemTypeId, PValue};

#[derive(Copy, Clone)]
pub struct OptDmgCandidate {
    pub type_id: ItemTypeId,
    pub price: PValue,
}
