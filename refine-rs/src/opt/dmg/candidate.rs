use crate::{AttrId, ItemTypeId, PValue, ctl::AttrMutation};

/// Mutated module which can be put into a free low slot once.
#[cfg_attr(feature = "serde", cfg_eval, serde_with::serde_as, derive(serde::Deserialize))]
#[derive(Clone)]
pub struct FitOptDmgCandidateMutated {
    pub(super) base_type_id: ItemTypeId,
    pub(super) mutator_type_id: ItemTypeId,
    #[cfg_attr(feature = "serde", serde(default), serde_as(as = "serde_with::Map<_, _>"))]
    pub(super) attrs: Vec<(AttrId, AttrMutation)>,
    pub(super) price: PValue,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgCandidateMutated {
    pub const fn new(base_type_id: ItemTypeId, mutator_type_id: ItemTypeId, price: PValue) -> Self {
        Self {
            base_type_id,
            mutator_type_id,
            attrs: Vec::new(),
            price,
        }
    }
    pub fn with_attrs(mut self, attrs: impl IntoIterator<Item = (AttrId, AttrMutation)>) -> Self {
        self.attrs.extend(attrs);
        self
    }
}
