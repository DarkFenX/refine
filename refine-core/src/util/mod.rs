//! Various helper entities used throughout the library.

pub(crate) use dmg_kinds::DmgKinds;
pub(crate) use float::{
    FLOAT_TOLERANCE, approx_eq, approx_le, ceil_f64_to_u32, ceil_tick, ceil_unerr, floor_tick, floor_unerr, round,
    round_exact, round_f64_to_i32, round_f64_to_u32, round_half_down, round_half_up, sig_round, sum_pai_owned,
    sum_pai_ref, trunc_f64_to_u32,
};
pub(crate) use func::vec_push_opt;
pub(crate) use iter_peek_prefetch::PrefetchPeekable;
pub(crate) use permutations::get_permutations;
pub(crate) use state::{State3, State4, State5};
pub(crate) use storage::{
    CMap, DenseId, PDense, PDensePool, PDenseRm, RMap, RMapRMap, RMapRMapRMap, RMapRSet, RMapVec, ROrdMap, ROrdSet,
    RSet, SDense, SDenseDefault, SDenseRSet, SmallRSet,
};
pub(crate) use traits::{LibConverter, LibDefault, LibGetId, LibIncrement, LibMax, LibNamed};
pub(crate) use xyz::Xyz;

mod dmg_kinds;
mod float;
mod func;
mod iter_peek_prefetch;
mod permutations;
mod state;
mod storage;
mod traits;
mod xyz;
