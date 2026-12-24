use crate::{ItemTypeId, PValue};

/// Best set of rigs and low slot modules for the free slots, its total price and DPS.
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct FitOptDmgResp {
    /// Types of rigs and non-mutated modules.
    pub type_ids: Vec<ItemTypeId>,
    /// Mutated modules, as indexes in the command's list of mutated candidates.
    pub mutated_indexes: Vec<usize>,
    pub price: PValue,
    pub dps: PValue,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgResp {
    pub(super) fn from_core(core_result: rc::opt::OptDmgResult) -> Self {
        Self {
            type_ids: core_result.unlimited_type_ids,
            mutated_indexes: core_result.mutated_indexes,
            price: core_result.price,
            dps: core_result.dps,
        }
    }
}
