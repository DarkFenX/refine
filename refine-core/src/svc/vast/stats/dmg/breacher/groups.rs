use itertools::Itertools;

use super::ticks::AggrBreacherTicks;
use crate::{PValue, util::RMap};

#[derive(Copy, Clone)]
pub(super) struct BreacherData<const N: usize> {
    // Each value is processed on its own, the same way
    pub(super) values: [PValue; N],
    pub(super) ticks: AggrBreacherTicks,
}

// Breachers grouped by their damage ticks, one entry per group
pub(super) struct BreacherGroups<const N: usize> {
    groups: Vec<BreacherData<N>>,
    // Positions of the groups by damage ticks. Filled only when there are more groups than a scan
    // handles
    index: RMap<AggrBreacherTicks, usize>,
}
impl<const N: usize> BreacherGroups<N> {
    const SCAN_LIMIT: usize = 8;

    pub(super) fn new() -> Self {
        Self {
            groups: Vec::new(),
            index: RMap::new(),
        }
    }
    /// Add a breacher as a new group, or merge it into the group with the same damage ticks.
    pub(super) fn add(&mut self, breacher: BreacherData<N>) {
        let position = match self.groups.len() > Self::SCAN_LIMIT {
            true => self.index.get(&breacher.ticks).copied(),
            false => self.groups.iter().position(|group| group.ticks == breacher.ticks),
        };
        match position {
            // Breachers with the same damage ticks act as one with the highest values among them
            Some(position) => raise_values(&mut self.groups[position].values, &breacher.values),
            None => {
                self.groups.push(breacher);
                let position = self.groups.len() - 1;
                match position {
                    // The first group past the limit, from now on all of them are indexed
                    Self::SCAN_LIMIT => self.index.extend(
                        self.groups
                            .iter()
                            .enumerate()
                            .map(|(position, group)| (group.ticks, position)),
                    ),
                    _ if position > Self::SCAN_LIMIT => {
                        self.index.insert(breacher.ticks, position);
                    }
                    _ => (),
                }
            }
        }
    }
    /// Breachers which set a maximum on some tick; those which never do are left out.
    pub(super) fn into_breachers(self) -> Vec<BreacherData<N>> {
        let mut breachers = self.groups;
        remove_dominated(&mut breachers);
        breachers
    }
}

/// Replace values with the other ones where those are higher.
pub(super) fn raise_values<const N: usize>(values: &mut [PValue; N], other_values: &[PValue; N]) {
    for (value, &other_value) in values.iter_mut().zip(other_values) {
        *value = (*value).max(other_value);
    }
}

/// Remove breachers which never set a maximum, because some breachers which have no downtime and
/// start no later have values at least as high (it can be one such breacher for each value).
fn remove_dominated<const N: usize>(breachers: &mut Vec<BreacherData<N>>) {
    if breachers.len() < 2 {
        return;
    }
    // Breachers with no downtime by the tick they start on, each with the highest values among
    // those which start no later
    let mut steps = breachers
        .iter()
        .filter_map(|breacher| match breacher.ticks {
            AggrBreacherTicks::Infinite(ticks) => Some((ticks.initial_delay, breacher.values)),
            _ => None,
        })
        .collect_vec();
    if steps.is_empty() {
        return;
    }
    steps.sort_unstable_by_key(|&(delay, _)| delay);
    for i in 1..steps.len() {
        let (_, prev_max_values) = steps[i - 1];
        raise_values(&mut steps[i].1, &prev_max_values);
    }
    breachers.retain(|breacher| {
        let delay = breacher.ticks.get_initial_delay();
        // A breacher with no downtime is compared with those which start earlier; no other one
        // starts on the same tick, since breachers with the same damage ticks are kept as one
        let covering_count = match breacher.ticks {
            AggrBreacherTicks::Infinite(..) => steps.partition_point(|&(step_delay, _)| step_delay < delay),
            _ => steps.partition_point(|&(step_delay, _)| step_delay <= delay),
        };
        match covering_count {
            0 => true,
            _ => {
                let (_, max_values) = &steps[covering_count - 1];
                breacher
                    .values
                    .iter()
                    .zip(max_values)
                    .any(|(value, max_value)| value > max_value)
            }
        }
    });
}
