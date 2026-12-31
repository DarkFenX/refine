//! Goes through sets of fixed candidates.
//!
//! For each set, the search for the rest of modules is done as if there was enough of CPU and
//! powergrid. If what it finds can be fitted, that is all, since something which only gives CPU or
//! powergrid can't make it better. Otherwise, the search is repeated with what there is, and with
//! every reasonable way to get more. They only change limits, so the set is prepared just once.
//!
//! All solar systems take tasks from the same queue, and a task can add other tasks. The better the
//! best known combination is, the more can be skipped. That is why something good is found for all
//! sets first, and only then searches go through the rest, starting from what can give the most. If
//! somebody has nothing to do, a search shares what it still has to go through.

pub use queue::OptDmgSearch;
pub(super) use set::SetSearch;
pub(super) use task::SearchTask;
pub(super) use worker::Worker;

mod fitting;
mod queue;
mod reach;
mod set;
mod task;
mod worker;
