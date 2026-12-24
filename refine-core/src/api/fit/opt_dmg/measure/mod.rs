//! Finds out what candidates do, by fitting them.
//!
//! The only things which are known in advance are which slots rigs and modules take, and that rigs
//! take calibration, and modules take CPU and powergrid. Everything else can be done by any item,
//! so it is measured: each candidate is fitted alone, then two of every type are fitted together,
//! and types are removed one by one. Types which do the same are represented by one of them. Which
//! types change others is taken from modifiers the calculator has when everything is fitted.

pub(super) use alone::{OptDmgAlone, OptDmgBase, OptDmgCandidate};
pub(super) use inputs::OptDmgInputs;
pub(super) use roles::{OptDmgRole, OptDmgType};

mod alone;
mod groups;
mod inputs;
mod relations;
mod roles;
mod together;
