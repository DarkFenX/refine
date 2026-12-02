use std::cmp::Reverse;

use itertools::Itertools;

use super::{groups::BreacherData, ticks::TickRange};
use crate::{Count, PValue};

// Sums of the highest value per tick over a span of ticks. Ticks are not walked one by one:
// breachers are ordered by a value, and for each breacher ticks on which it is the strongest of
// those which deal damage are counted
pub(super) struct BreacherSweep<'a, const N: usize> {
    tracked: Vec<TrackedBreacher<'a, N>>,
}
impl<'a, const N: usize> BreacherSweep<'a, N> {
    pub(super) fn new(breachers: &'a [BreacherData<N>]) -> Self {
        Self {
            tracked: breachers
                .iter()
                .map(|breacher| TrackedBreacher {
                    breacher,
                    value: PValue::ZERO,
                    max_dmg_range_len: breacher.ticks.get_max_dmg_range_len(),
                    dmg_range: TickRange::PAST,
                    max_ticks: Count::ZERO,
                })
                .collect_vec(),
        }
    }
    /// For each value, sum of the highest one over ticks of one loop of the breachers, and count
    /// of those ticks. A loop longer than the limit is cut to it.
    pub(super) fn get_loop_dmg_sums(self, tick_limit: Count) -> ([PValue; N], Count) {
        let loop_tick_count = self.get_loop_tick_count().min(tick_limit);
        let max_delay_tick = self.get_max_delay_tick();
        let loop_range = TickRange {
            start: max_delay_tick,
            end: max_delay_tick + loop_tick_count,
        };
        let dmg_sums = self.get_dmg_sums_with(|sweep| sweep.add_max_ticks(loop_range));
        (dmg_sums, loop_tick_count)
    }
    /// For each value, sum of the highest one over all the ticks before the stop tick.
    pub(super) fn get_dmg_sums_until(self, stop_tick: Count) -> [PValue; N] {
        let loop_tick_count = self.get_loop_tick_count();
        let max_delay_tick = self.get_max_delay_tick();
        self.get_dmg_sums_with(|sweep| sweep.add_max_ticks_until(stop_tick, max_delay_tick, loop_tick_count))
    }
    // Once the longest starting delay is over, breachers repeat what they do with this period
    fn get_loop_tick_count(&self) -> Count {
        self.tracked
            .iter()
            .map(|v| v.breacher.ticks.get_loop_len())
            .reduce(Count::lcm_saturating)
            .unwrap_or(Count::ONE)
    }
    fn get_max_delay_tick(&self) -> Count {
        self.tracked
            .iter()
            .map(|v| v.breacher.ticks.get_initial_delay())
            .max()
            .unwrap_or(Count::ZERO)
    }
    fn get_dmg_sums_with<F>(mut self, count_ticks: F) -> [PValue; N]
    where
        F: Fn(&mut Self),
    {
        let mut dmg_sums = [PValue::ZERO; N];
        for (i, dmg_sum) in dmg_sums.iter_mut().enumerate() {
            // Tick counts depend only on the order of breachers, so after the first value they are
            // counted again only if the order by the value is different
            if i == 0
                || !self
                    .tracked
                    .is_sorted_by(|a, b| a.breacher.values[i] >= b.breacher.values[i])
            {
                self.sort(i);
                count_ticks(&mut self);
            }
            *dmg_sum = self
                .tracked
                .iter()
                .map(|v| v.breacher.values[i] * v.max_ticks.into_pvalue())
                .sum();
        }
        dmg_sums
    }
    // Sort breachers from the strongest to the weakest by the value, and reset what is tracked
    fn sort(&mut self, value_index: usize) {
        for tracked in self.tracked.iter_mut() {
            tracked.value = tracked.breacher.values[value_index];
            tracked.dmg_range = TickRange::PAST;
            tracked.max_ticks = Count::ZERO;
        }
        // Of equally strong breachers, those which deal damage for longer without a break go
        // first, to have less segments
        self.tracked
            .sort_unstable_by_key(|v| Reverse((v.value, v.max_dmg_range_len)));
    }
    // For each of sorted breachers count ticks of the range, on which it is the strongest of the
    // breachers which deal damage, and add the count to what the breacher has. Tick ranges passed
    // between sorts should go one after another
    fn add_max_ticks(&mut self, tick_range: TickRange) {
        let mut tick = tick_range.start;
        while tick < tick_range.end {
            // The strongest breacher which deals damage on the tick stays the strongest one until
            // it stops, or until a stronger one starts. Weaker ones change nothing meanwhile and
            // are not checked
            let mut segment_end = tick_range.end;
            for tracked in self.tracked.iter_mut() {
                if tracked.dmg_range.end <= tick {
                    tracked.dmg_range = tracked.breacher.ticks.get_dmg_range(tick);
                }
                if tracked.dmg_range.start <= tick {
                    segment_end = segment_end.min(tracked.dmg_range.end);
                    tracked.max_ticks += segment_end - tick;
                    break;
                }
                segment_end = segment_end.min(tracked.dmg_range.start);
            }
            tick = segment_end;
        }
    }
    // Count ticks as add_max_ticks() does, for all the ticks before the stop tick. Breachers
    // should be just sorted
    fn add_max_ticks_until(&mut self, stop_tick: Count, max_delay_tick: Count, loop_tick_count: Count) {
        // Loops start only after longest starting delay is done
        let full_loops = match stop_tick > max_delay_tick {
            true => (stop_tick - max_delay_tick) / loop_tick_count,
            false => Count::ZERO,
        };
        // Ticks of one loop are walked once, however many loops there are. They go first, while
        // there is nothing else in the counts to multiply
        if full_loops > Count::ZERO {
            let loop_range = TickRange {
                start: max_delay_tick,
                end: max_delay_tick + loop_tick_count,
            };
            self.add_max_ticks(loop_range);
            for tracked in self.tracked.iter_mut() {
                tracked.dmg_range = TickRange::PAST;
                tracked.max_ticks = tracked.max_ticks * full_loops;
            }
        }
        // Ticks before loops start
        let early_range = TickRange {
            start: Count::ZERO,
            end: max_delay_tick.min(stop_tick),
        };
        self.add_max_ticks(early_range);
        // Ticks after loops
        let late_range = TickRange {
            start: max_delay_tick + loop_tick_count * full_loops,
            end: stop_tick,
        };
        self.add_max_ticks(late_range);
    }
}

struct TrackedBreacher<'a, const N: usize> {
    breacher: &'a BreacherData<N>,
    // What breachers are sorted by, kept here so that a comparison does not go to the breachers:
    // the value of the current order, and length of the longest damage range
    value: PValue,
    max_dmg_range_len: Count,
    // The one the tick the breacher was last checked on belongs to, or the first one after it
    dmg_range: TickRange,
    // Count of ticks on which the breacher is the strongest of those which deal damage
    max_ticks: Count,
}
