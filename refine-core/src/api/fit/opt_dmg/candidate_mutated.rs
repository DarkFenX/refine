use crate::{AttrId, ItemTypeId, PValue, UnitInterval};

/// Mutated module, which exists in one instance.
#[derive(Clone)]
pub struct OptDmgCandidateMutated {
    pub base_type_id: ItemTypeId,
    pub mutator_type_id: ItemTypeId,
    pub rolls: Vec<(AttrId, UnitInterval)>,
    pub price: PValue,
}
