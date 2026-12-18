use crate::rd::RAttrId;

#[derive(Clone, Debug, thiserror::Error)]
#[error("data has {count} attributes, at most {} are supported", RAttrId::MAX_INDEX + 1)]
pub struct AttrCountError {
    pub count: usize,
}
