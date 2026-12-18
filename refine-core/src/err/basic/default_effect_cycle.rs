use crate::ItemId;

#[derive(Clone, Debug, thiserror::Error)]
#[error("default effect of item {item_id} does not cycle")]
pub struct DefaultEffectCycleError {
    pub item_id: ItemId,
}
