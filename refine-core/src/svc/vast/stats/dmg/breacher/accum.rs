// In this module, there are two different accumulators for breacher damage:
//
// - regular (non-applied): provides stats in a form of "absolute limit + relative limit" pair, but
//   this solution is approximate. This approximation breaks when there are e.g. 2 breachers which
//   deal [0 abs + 100% rel] and [1000 abs + 0% rel] during the same tick, the accumulator will
//   aggregate it into [1000 abs + 100% rel], which is not how it is supposed to work;
// - applied: this accumulator takes extra context and provides accurate number of applied damage.
//
// They are two different entities exactly because it is impossible to build the second one
// (accurate solution) on top of the first one (approximate solution).
//
// What differs between them is the values a breacher gets when it is added: two limits in the
// regular accumulator, one damage figure in the applied one. Everything after that is shared: for
// each value on its own, the highest one among breachers which deal damage is taken on every tick.

use std::cmp::Reverse;

use itertools::Itertools;

use super::{
    conv::cseq_to_ticks,
    shared::{duration_to_ticks_floor, ticks_to_duration},
    ticks::{AggrBreacherTicks, TickRange},
};
use crate::{
    Count, PValue, Value,
    def::SERVER_TICK_HZ,
    nd::{NEffectBreacherOutputGetter, NEffectOutputGetter},
    rd::{REffect, REffectProjOpcSpec},
    stats::{StatCritOptions, StatDmgEntryBreacher, StatTime, StatTimeOptions},
    svc::{
        Calc, EffectSpec, SvcCtx,
        cycle::{CSeqHardDtFull, CycleDataFull, CycleSeq},
    },
    ud::UItemId,
    util::RMap,
};

const TICKS_LIMIT: Count = Count::from_f64_rounded(StatTime::MAX.into_f64()) * Count::from_u32(SERVER_TICK_HZ as u32);

////////////////////////////////////////////////////////////////////////////////////////////////////
// Interface for damage stat getters
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc::vast::stats::dmg) trait BreacherAccum {
    // Breacher part of a damage stat entry
    type Dmg;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    );
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (Self::Dmg, Self::Dmg);
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Regular accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc::vast::stats::dmg) struct RegularBreacherAccum {
    // Values are absolute and relative limits
    data: BreacherGroups<2>,
}
impl RegularBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new() -> Self {
        Self {
            data: BreacherGroups::new(),
        }
    }
}
impl BreacherAccum for RegularBreacherAccum {
    type Dmg = StatDmgEntryBreacher;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    ) {
        // Base output
        let Some(output) = ospec.base.get(ctx, calc, item_uid, effect, ()) else {
            return;
        };
        // Cycle sequence conversion
        let Some(ticks) = cseq_to_ticks(cseq, output) else {
            return;
        };
        self.data.add(BreacherData {
            values: [
                output.get_instance().absolute_max,
                output.get_instance().relative_max.into_pvalue(),
            ],
            ticks,
        });
    }
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (StatDmgEntryBreacher, StatDmgEntryBreacher) {
        let ([dps_abs, dps_rel], [volley_abs, volley_rel]) = self.data.get_dps_and_volley(time_options);
        (
            StatDmgEntryBreacher {
                absolute_max: dps_abs,
                relative_max: dps_rel,
            },
            StatDmgEntryBreacher {
                absolute_max: volley_abs,
                relative_max: volley_rel,
            },
        )
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Applied accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc::vast::stats::dmg) struct AppliedBreacherAccum {
    // The value is damage against the projectee
    data: BreacherGroups<1>,
    crit_options: StatCritOptions,
    projectee_uid: UItemId,
    // Read when the first breacher is added
    projectee_hp: Option<PValue>,
}
impl AppliedBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new(crit_options: StatCritOptions, projectee_uid: UItemId) -> Self {
        Self {
            data: BreacherGroups::new(),
            crit_options,
            projectee_uid,
            projectee_hp: None,
        }
    }
}
impl BreacherAccum for AppliedBreacherAccum {
    type Dmg = PValue;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    ) {
        let (crit_options, projectee_uid) = (self.crit_options, self.projectee_uid);
        // Base output
        let Some(output) = ospec.base.get(ctx, calc, item_uid, effect, ()) else {
            return;
        };
        // Applied output against target HP
        let projectee_hp = *self.projectee_hp.get_or_insert_with(|| {
            PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().shield_capacity,
                Value::ZERO,
            )) + PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().armor_hp,
                Value::ZERO,
            )) + PValue::from_finite_value_clamped(calc.get_item_oattr_ffb_extra(
                ctx,
                projectee_uid,
                ctx.ac().hp,
                Value::ZERO,
            ))
        });
        let mut applied = output
            .get_instance()
            .absolute_max
            .min(output.get_instance().relative_max.into_pvalue() * projectee_hp);
        if applied == PValue::ZERO {
            return;
        }
        // Projection multiplication
        if let Some(proj_mult_getter) = ospec.proj_mult_chance {
            let proj_data =
                ctx.eff_projs
                    .get_or_make_proj_data(ctx.u_data, EffectSpec::new(item_uid, effect.rid), projectee_uid);
            applied *=
                proj_mult_getter.get_proj_mult(ctx, calc, item_uid, effect, projectee_uid, proj_data, crit_options);
            if applied == PValue::ZERO {
                return;
            }
        };
        // Resists
        if let Some(resist) = ospec.resist
            && let Some(resist_mult) = resist.get_mult_by_projection(ctx, calc, item_uid, projectee_uid)
        {
            applied *= resist_mult;
            if applied == PValue::ZERO {
                return;
            }
        }
        // Cycle sequence conversion
        let Some(ticks) = cseq_to_ticks(cseq, output) else {
            return;
        };
        self.data.add(BreacherData {
            values: [applied],
            ticks,
        });
    }
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (PValue, PValue) {
        let ([dps], [volley]) = self.data.get_dps_and_volley(time_options);
        (dps, volley)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Shared logic
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
struct BreacherData<const N: usize> {
    // Each value is processed on its own, the same way
    values: [PValue; N],
    ticks: AggrBreacherTicks,
}

// Breachers grouped by their damage ticks, one entry per group
struct BreacherGroups<const N: usize> {
    groups: Vec<BreacherData<N>>,
    // Positions of the groups by damage ticks. Filled only when there are more groups than a scan
    // handles
    index: RMap<AggrBreacherTicks, usize>,
}
impl<const N: usize> BreacherGroups<N> {
    const SCAN_LIMIT: usize = 8;

    fn new() -> Self {
        Self {
            groups: Vec::new(),
            index: RMap::new(),
        }
    }
    /// Add a breacher as a new group, or merge it into the group with the same damage ticks.
    fn add(&mut self, breacher: BreacherData<N>) {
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
    /// Dps and volley for each value.
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> ([PValue; N], [PValue; N]) {
        let mut breachers = self.groups;
        remove_dominated(&mut breachers);
        // Only a simulation can be limited by time. The time is found before stats are calculated
        // to have one call of each function below, which lets the compiler inline them
        let time = match time_options {
            StatTimeOptions::Burst(..) => None,
            StatTimeOptions::Sim(sim_options) => sim_options.time.map(|v| v.into_pvalue()),
        };
        match time {
            Some(time) if time > PValue::ZERO => {
                (get_dps_by_time(&breachers, time), get_volley_by_time(&breachers, time))
            }
            _ => (get_dps(&breachers), get_volley(&breachers)),
        }
    }
}

fn get_dps<const N: usize>(breachers: &[BreacherData<N>]) -> [PValue; N] {
    if breachers.is_empty() {
        return [PValue::ZERO; N];
    };
    let max_values = get_max_values(breachers);
    // Shortcut - if breachers with max values are applying their damage without downtime, no
    // complex calcs needed
    if (0..N).all(|i| {
        breachers
            .iter()
            .any(|v| v.values[i] >= max_values[i] && matches!(v.ticks, AggrBreacherTicks::Infinite(..)))
    }) {
        return max_values.map(|v| v * PValue::SERVER_TICK_HZ);
    }
    // General solution is go tick-to-tick until items are looped, pick max for each tick, and
    // then calculate average. Total count of ticks we consider is limited by 1 day to avoid
    // excessively cpu-heavy configurations
    let loop_tick_count = breachers
        .iter()
        .map(|v| v.ticks.get_loop_len())
        .reduce(Count::lcm_saturating)
        .unwrap()
        .min(TICKS_LIMIT);
    let max_delay_tick = breachers.iter().map(|v| v.ticks.get_initial_delay()).max().unwrap();
    let loop_range = TickRange {
        start: max_delay_tick,
        end: max_delay_tick + loop_tick_count,
    };
    let loop_dmg_sums = get_dmg_sums(breachers, |tracked| add_max_ticks(tracked, loop_range));
    loop_dmg_sums.map(|v| v / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ)
}

fn get_dps_by_time<const N: usize>(breachers: &[BreacherData<N>], time: PValue) -> [PValue; N] {
    if breachers.is_empty() {
        return [PValue::ZERO; N];
    };
    // The tick after the last tick which should be included in stats
    let stop_tick = duration_to_ticks_floor(time) + Count::ONE;
    let max_values = get_max_values(breachers);
    // Shortcut - if breachers with max values are applying their damage on every tick, no complex
    // calcs needed
    if (0..N).all(|i| {
        breachers
            .iter()
            .any(|v| v.values[i] >= max_values[i] && v.ticks.is_permanent())
    }) {
        return max_values.map(|v| v * stop_tick.into_pvalue() / time);
    }
    // How many ticks does a loop take
    let loop_tick_count = breachers
        .iter()
        .map(|v| v.ticks.get_loop_len())
        .reduce(Count::lcm_saturating)
        .unwrap();
    let max_delay_tick = breachers.iter().map(|v| v.ticks.get_initial_delay()).max().unwrap();
    let dmg_sums = get_dmg_sums(breachers, |tracked| {
        add_max_ticks_until(tracked, stop_tick, max_delay_tick, loop_tick_count)
    });
    dmg_sums.map(|v| v / time)
}

fn get_volley<const N: usize>(breachers: &[BreacherData<N>]) -> [PValue; N] {
    get_max_values(breachers)
}

fn get_volley_by_time<const N: usize>(breachers: &[BreacherData<N>], time: PValue) -> [PValue; N] {
    let mut volley = [PValue::ZERO; N];
    for breacher in breachers.iter() {
        if time < ticks_to_duration(breacher.ticks.get_initial_delay()) {
            continue;
        }
        raise_values(&mut volley, &breacher.values);
    }
    volley
}

fn get_max_values<const N: usize>(breachers: &[BreacherData<N>]) -> [PValue; N] {
    let mut max_values = [PValue::ZERO; N];
    for (i, max_value) in max_values.iter_mut().enumerate() {
        *max_value = breachers.iter().map(|v| v.values[i]).max().unwrap_or(PValue::ZERO);
    }
    max_values
}

/// Replace values with the other ones where those are higher.
fn raise_values<const N: usize>(values: &mut [PValue; N], other_values: &[PValue; N]) {
    for (value, &other_value) in values.iter_mut().zip(other_values) {
        *value = (*value).max(other_value);
    }
}

/// For each value, sum of the highest one over ticks the function counts.
fn get_dmg_sums<const N: usize, F>(breachers: &[BreacherData<N>], count_ticks: F) -> [PValue; N]
where
    F: Fn(&mut [TrackedBreacher<N>]),
{
    let mut tracked = TrackedBreacher::track(breachers);
    let mut dmg_sums = [PValue::ZERO; N];
    for (i, dmg_sum) in dmg_sums.iter_mut().enumerate() {
        // Tick counts depend only on the order of breachers, so after the first value they are
        // counted again only if the order by the value is different
        if i == 0 || !tracked.is_sorted_by(|a, b| a.breacher.values[i] >= b.breacher.values[i]) {
            sort_tracked(&mut tracked, i);
            count_ticks(&mut tracked);
        }
        *dmg_sum = tracked
            .iter()
            .map(|v| v.breacher.values[i] * v.max_ticks.into_pvalue())
            .sum();
    }
    dmg_sums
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
impl<'a, const N: usize> TrackedBreacher<'a, N> {
    fn track(breachers: &'a [BreacherData<N>]) -> Vec<Self> {
        breachers
            .iter()
            .map(|breacher| Self {
                breacher,
                value: PValue::ZERO,
                max_dmg_range_len: breacher.ticks.get_max_dmg_range_len(),
                dmg_range: TickRange::PAST,
                max_ticks: Count::ZERO,
            })
            .collect_vec()
    }
}

/// Sort breachers from the strongest to the weakest by the value, and reset what is tracked.
///
/// Tick counts depend only on the order, so they are valid for any other value the breachers have
/// in the same order.
fn sort_tracked<const N: usize>(breachers: &mut [TrackedBreacher<N>], value_index: usize) {
    for tracked in breachers.iter_mut() {
        tracked.value = tracked.breacher.values[value_index];
        tracked.dmg_range = TickRange::PAST;
        tracked.max_ticks = Count::ZERO;
    }
    // Of equally strong breachers, those which deal damage for longer without a break go first,
    // to have less segments
    breachers.sort_unstable_by_key(|v| Reverse((v.value, v.max_dmg_range_len)));
}

/// For each of sorted breachers count ticks of the range, on which it is the strongest of the
/// breachers which deal damage, and add the count to what the breacher has.
///
/// Tick ranges passed between sorts should go one after another.
fn add_max_ticks<const N: usize>(breachers: &mut [TrackedBreacher<N>], tick_range: TickRange) {
    let mut tick = tick_range.start;
    while tick < tick_range.end {
        // The strongest breacher which deals damage on the tick stays the strongest one until it
        // stops, or until a stronger one starts. Weaker ones change nothing meanwhile and are not
        // checked
        let mut segment_end = tick_range.end;
        for tracked in breachers.iter_mut() {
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

/// Count ticks as `add_max_ticks()` does, for all the ticks before the stop tick. Breachers should
/// be just sorted.
fn add_max_ticks_until<const N: usize>(
    breachers: &mut [TrackedBreacher<N>],
    stop_tick: Count,
    max_delay_tick: Count,
    loop_tick_count: Count,
) {
    // Loops start only after longest starting delay is done
    let full_loops = match stop_tick > max_delay_tick {
        true => (stop_tick - max_delay_tick) / loop_tick_count,
        false => Count::ZERO,
    };
    // Ticks of one loop are walked once, however many loops there are. They go first, while there
    // is nothing else in the counts to multiply
    if full_loops > Count::ZERO {
        let loop_range = TickRange {
            start: max_delay_tick,
            end: max_delay_tick + loop_tick_count,
        };
        add_max_ticks(breachers, loop_range);
        for tracked in breachers.iter_mut() {
            tracked.dmg_range = TickRange::PAST;
            tracked.max_ticks = tracked.max_ticks * full_loops;
        }
    }
    // Ticks before loops start
    let early_range = TickRange {
        start: Count::ZERO,
        end: max_delay_tick.min(stop_tick),
    };
    add_max_ticks(breachers, early_range);
    // Ticks after loops
    let late_range = TickRange {
        start: max_delay_tick + loop_tick_count * full_loops,
        end: stop_tick,
    };
    add_max_ticks(breachers, late_range);
}
