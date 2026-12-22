//! Twins are items which share one container with values. Here are keys which tell twins apart, a
//! filter which rules out items without twins, sets of twins, and finding and separating them.

pub(super) use filter::TwinFilter;
pub(super) use item_info::ItemTwinInfo;
pub(super) use key::TwinKey;
pub(super) use set::TwinSet;

mod avd_exts;
mod filter;
mod item_info;
mod key;
mod set;
