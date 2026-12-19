use crate::Count;

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct StatSlotUnordered {
    pub used: Count,
    pub total: Option<Count>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct StatSlotOrdered {
    pub used_items: Count,
    pub used_max: Count,
    pub total: Option<Count>,
}
