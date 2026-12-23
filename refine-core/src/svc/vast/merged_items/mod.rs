//! Lots of stats and validations process items of a fit in a loop. When a fit has several twins
//! (items with the same attribute values), it is enough to process just one of them.

pub(crate) use cache::MergedItemsCache;
pub(in crate::svc::vast) use merged_items::MergedItemsKey;

mod cache;
mod merged_items;
