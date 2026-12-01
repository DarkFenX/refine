use crate::{Count, ItemTypeId, trial::TryItemInfo};

/// Item types a fit stays valid with, and how many items of each type it can take.
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde::Serialize),
    serde(transparent)
)]
#[derive(Clone)]
pub struct FitTryItemsResp {
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub counts: Vec<TryItemInfo>,
}
impl FitTryItemsResp {
    pub fn get_count(&self, type_id: &ItemTypeId) -> Option<Count> {
        self.counts.iter().find_map(|info| match info.type_id == *type_id {
            true => Some(info.count),
            false => None,
        })
    }
}
