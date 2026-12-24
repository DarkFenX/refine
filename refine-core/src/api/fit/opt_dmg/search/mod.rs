//! Search which finds the best set of candidates without trying every one of them.
//!
//! It is made for modules which make weapons deal more damage or shoot faster, including those
//! which are better together because of set bonuses. What modules do is described with a formula,
//! which gives the same result as the stat, but takes a lot less time. All the numbers in it are
//! measured with the stat, one attribute after another, so it does not have to know how the stat
//! works. Then it is compared to the stat for various sets of modules. If there is any difference,
//! some of modules are not suitable for the search, and have to be fixed.
//!
//! Sets are built one module after another, the ones which are strongest alone go first. Before
//! going through what can be added to a set, there are two checks of what it can give at most:
//! - each remaining slot has the best values candidates can have for the remaining money, CPU and
//!   powergrid. Values of different attributes can come from different candidates;
//! - money and resources have a price, and each remaining slot has a candidate which gives the most
//!   after it paid for what it uses. A candidate can be in several slots.
//!
//! If that is not enough to have more than the best set found so far, everything which includes the
//! set is skipped. A set which can be the best one is always checked with real modules.
//!
//! Damage over limited time changes in steps, since weapons make a whole number of shots, and two
//! modules can add a shot together when none of them does it alone. Over unlimited time, reloads
//! make faster weapons worth less. So, what modules do is always measured with burst damage. How
//! damage over time depends on how fast weapons shoot is measured separately, as a table.

pub(super) use basis::{SearchBasis, SearchInput, SearchTables};
pub(super) use items::{SearchCandidate, SearchCandidates};
pub(super) use space::Room;
pub(super) use worker::{SearchCache, SearchWorker};

mod basis;
mod columns;
mod formula;
mod formulas;
mod items;
mod limits;
mod prices;
mod space;
mod stand_in;
mod steps;
mod suitability;
mod worker;
