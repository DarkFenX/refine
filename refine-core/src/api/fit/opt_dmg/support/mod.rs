pub(super) use fitted::OptDmgFitted;
pub(super) use fitting::{FITTING_TOLERANCE, OptDmgFitting, OptDmgResource, OptDmgResources};
pub(super) use hard_limits::OptDmgHardLimits;
pub(super) use item::OptDmgItem;
pub(super) use sets::{MAX_SETS, OptDmgSet, Visit};
pub(super) use stat::OptDmgStat;
pub(super) use validation::OptDmgValidation;

mod fitted;
mod fitting;
mod hard_limits;
mod item;
mod sets;
mod shared;
mod stat;
mod validation;
