pub use option::OptionExt;
pub(in crate::svc::vast) use option::{DefOption, DefOptionExt};
pub(in crate::svc::vast) use rounding::{float_unerr_round, get_optimistic_val, get_pessimistic_val};
pub(in crate::svc::vast) use slot::get_attr_as_count;

mod option;
mod rounding;
mod slot;
