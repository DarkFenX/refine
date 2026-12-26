//! Views define which values code gets when it reads attributes of an item.
//!
//! - `UItemId`: regular values;
//! - `ItemWithoutCharge`: values as if item had no charge. Used for cycles of modules which ran out
//!   of charges.

pub(crate) use item_view::CalcItemView;
pub(crate) use without_charge::ItemWithoutCharge;

mod item_view;
mod regular;
mod without_charge;
