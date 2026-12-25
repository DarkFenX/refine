use std::sync::Arc;

use super::{
    fitting::{AddedFitting, FittingSearch},
    set::{PreparedSet, SetSearch},
};
use crate::{PValue, Value, api::fit::opt_dmg::support::OptDmgSet};

pub(super) enum Task {
    /// Prepare a set, and find something good for it.
    Set(OptDmgSet),
    /// Find ways to get more CPU and powergrid.
    Fitting(FittingSearch),
    /// Find something good after more of CPU and powergrid was added.
    AddedFitting(Arc<PreparedSet>, AddedFitting),
    Search(Arc<SetSearch>, SearchTask),
}
impl Task {
    /// The better the best known set is, the more can be skipped. So, something good is found for
    /// everything first. Then the most promising parts of all searches go, whatever set they are
    /// for.
    pub(super) fn get_priority(&self) -> TaskPriority {
        let (stage, highest_dps) = match self {
            Self::Set(..) => (4, Value::ZERO),
            Self::AddedFitting(..) | Self::Search(_, SearchTask::Start) => (3, Value::ZERO),
            Self::Fitting(fitting_search) => (2, -PValue::from_usize(fitting_search.module_count)),
            Self::Search(_, SearchTask::Extend { highest_dps, .. }) => (1, highest_dps.into_value()),
        };
        TaskPriority { stage, highest_dps }
    }
}

/// Part of a search.
pub(in crate::api::fit::opt_dmg) enum SearchTask {
    /// Find some good set, and list all ways to share slots between kinds.
    Start,
    /// Go through everything which can be added to a set.
    Extend {
        split: usize,
        // Positions of items
        set: Vec<usize>,
        from: usize,
        // What it can give at most
        highest_dps: PValue,
    },
}

/// The highest one goes first.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
pub(super) struct TaskPriority {
    stage: u8,
    highest_dps: Value,
}
