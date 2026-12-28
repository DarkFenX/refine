//! Helper functions.

pub(in crate::svc) use attr_flag::{is_attr_flag_set, is_oattr_flag_set};
pub(crate) use effect_duration::get_effect_duration_s;
pub(in crate::svc) use effect_duration::{get_espec_duration_s, is_duration_attr_valid};
pub(in crate::svc) use effect_proj::get_espec_proj_mult;
pub(crate) use item_mobility::{get_sig_radius, get_speed};

mod attr_flag;
mod effect_duration;
mod effect_proj;
mod item_mobility;
