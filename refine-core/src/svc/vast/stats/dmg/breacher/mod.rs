//! In this module, there are two different accumulators for breacher damage:
//!
//! - regular (non-applied): provides stats in a form of "absolute limit + relative limit" pair, but
//!   this solution is approximate. This approximation breaks when there are e.g. 2 breachers which
//!   deal \[0 abs + 100% rel\] and \[1000 abs + 0% rel\] during the same tick, the accumulator will
//!   aggregate it into \[1000 abs + 100% rel\], which is not how it is supposed to work;
//! - applied: this accumulator takes extra context and provides accurate number of applied damage.
//!
//! They are two different entities exactly because it is impossible to build the second one
//! (accurate solution) on top of the first one (approximate solution).
//!
//! What differs between them is the values a breacher gets when it is added: two limits in the
//! regular accumulator, one damage figure in the applied one. Everything after that is shared: for
//! each value on its own, the highest one among breachers which deal damage is taken on every tick.

pub(in crate::svc::vast::stats::dmg) use accum::{AppliedBreacherAccum, BreacherAccum, RegularBreacherAccum};

mod accum;
mod conv;
mod dps_volley;
mod groups;
mod shared;
mod sweep;
mod ticks;
