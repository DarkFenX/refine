use crate::{ItemTypeId, PValue};

/// Best set of damage modules for the free low slots, its total price and DPS.
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone)]
pub struct FitOptDmgResp {
    pub type_ids: Vec<ItemTypeId>,
    pub price: PValue,
    pub dps: PValue,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgResp {
    pub(in crate::opt::dmg) fn from_core(core_result: rc::opt::OptDmgResult) -> Self {
        Self {
            type_ids: core_result.type_ids,
            price: core_result.price,
            dps: core_result.dps,
        }
    }
}
