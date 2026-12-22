pub(crate) use id::DenseId;
pub(crate) use primary::PDense;
pub(crate) use primary_pool::PDensePool;
pub(crate) use primary_rm::PDenseRm;
pub(crate) use secondary::{SDense, SDenseDefault};

mod id;
mod primary;
mod primary_pool;
mod primary_rm;
mod secondary;
