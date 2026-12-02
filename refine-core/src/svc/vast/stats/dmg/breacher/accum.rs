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

use std::cmp::Reverse;

use itertools::Itertools;

use super::{
    conv::cseq_to_ticks,
    shared::{duration_to_ticks_floor, ticks_to_duration},
    ticks::{AggrBreacherTicks, TickRange},
};
use crate::{
    Count, PValue, UnitInterval, Value,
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
    // Breachers with the same damage ticks, in a form stats are calculated from
    type Breacher;

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    );
    /// Breachers which set a maximum on some tick; those which never do are left out.
    fn into_breachers(self) -> Vec<Self::Breacher>;
    fn get_dps(breachers: &[Self::Breacher]) -> Self::Dmg;
    fn get_dps_by_time(breachers: &[Self::Breacher], time: PValue) -> Self::Dmg;
    fn get_volley(breachers: &[Self::Breacher]) -> Self::Dmg;
    fn get_volley_by_time(breachers: &[Self::Breacher], time: PValue) -> Self::Dmg;
    fn get_dps_and_volley(self, time_options: StatTimeOptions) -> (Self::Dmg, Self::Dmg)
    where
        Self: Sized,
    {
        let breachers = self.into_breachers();
        match time_options {
            StatTimeOptions::Burst(..) => (Self::get_dps(&breachers), Self::get_volley(&breachers)),
            StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                Some(time) if time > PValue::ZERO => (
                    Self::get_dps_by_time(&breachers, time),
                    Self::get_volley_by_time(&breachers, time),
                ),
                _ => (Self::get_dps(&breachers), Self::get_volley(&breachers)),
            },
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Regular accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast::stats::dmg) struct BreacherData {
    absolute_max: PValue,
    relative_max: UnitInterval,
    ticks: AggrBreacherTicks,
}

impl TickedBreacher for BreacherData {
    fn get_ticks(&self) -> &AggrBreacherTicks {
        &self.ticks
    }
}

pub(in crate::svc::vast::stats::dmg) struct RegularBreacherAccum {
    data: BreacherGroups<BreacherData>,
}
impl RegularBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new() -> Self {
        Self {
            data: BreacherGroups::new(),
        }
    }
    // Sums of the highest absolute and relative values over ticks the function counts
    fn get_dmg_sums<F>(breachers: &[BreacherData], count_ticks: F) -> (PValue, PValue)
    where
        F: Fn(&mut [TrackedBreacher<BreacherData>]),
    {
        let mut breachers = TrackedBreacher::track(breachers);
        sort_tracked(&mut breachers, |v| v.absolute_max);
        count_ticks(&mut breachers);
        let dmg_abs = breachers
            .iter()
            .map(|v| v.breacher.absolute_max * v.max_ticks.into_pvalue())
            .sum();
        // Ticks are counted again only if the order by relative value is different
        if !breachers.is_sorted_by(|a, b| a.breacher.relative_max >= b.breacher.relative_max) {
            sort_tracked(&mut breachers, |v| v.relative_max.into_pvalue());
            count_ticks(&mut breachers);
        }
        let dmg_rel = breachers
            .iter()
            .map(|v| v.breacher.relative_max.into_pvalue() * v.max_ticks.into_pvalue())
            .sum();
        (dmg_abs, dmg_rel)
    }
}
impl BreacherAccum for RegularBreacherAccum {
    type Dmg = StatDmgEntryBreacher;
    type Breacher = BreacherData;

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
        let breacher = BreacherData {
            absolute_max: output.get_instance().absolute_max,
            relative_max: output.get_instance().relative_max,
            ticks,
        };
        // Breachers with the same damage ticks act as one with the highest limits among them
        self.data.add(breacher, |group| {
            group.absolute_max = group.absolute_max.max(breacher.absolute_max);
            group.relative_max = group.relative_max.max(breacher.relative_max);
        });
    }
    fn into_breachers(self) -> Vec<BreacherData> {
        let mut breachers = self.data.into_groups();
        remove_dominated(&mut breachers, |v| {
            (&v.ticks, v.absolute_max, v.relative_max.into_pvalue())
        });
        breachers
    }
    fn get_dps(breachers: &[BreacherData]) -> StatDmgEntryBreacher {
        if breachers.is_empty() {
            return StatDmgEntryBreacher {
                absolute_max: PValue::ZERO,
                relative_max: PValue::ZERO,
            };
        };
        let max_dmg_abs = breachers.iter().map(|v| v.absolute_max).max().unwrap();
        let max_dmg_rel = breachers.iter().map(|v| v.relative_max).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage without downtime, no
        // complex calcs needed
        if breachers
            .iter()
            .any(|v| v.absolute_max >= max_dmg_abs && matches!(v.ticks, AggrBreacherTicks::Infinite(..)))
            && breachers
                .iter()
                .any(|v| v.relative_max >= max_dmg_rel && matches!(v.ticks, AggrBreacherTicks::Infinite(..)))
        {
            return StatDmgEntryBreacher {
                absolute_max: max_dmg_abs * PValue::SERVER_TICK_HZ,
                relative_max: max_dmg_rel.into_pvalue() * PValue::SERVER_TICK_HZ,
            };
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
        let (loop_dmg_abs, loop_dmg_rel) = Self::get_dmg_sums(breachers, |tracked| add_max_ticks(tracked, loop_range));
        StatDmgEntryBreacher {
            absolute_max: loop_dmg_abs / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ,
            relative_max: loop_dmg_rel / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ,
        }
    }
    fn get_dps_by_time(breachers: &[BreacherData], time: PValue) -> StatDmgEntryBreacher {
        if breachers.is_empty() {
            return StatDmgEntryBreacher {
                absolute_max: PValue::ZERO,
                relative_max: PValue::ZERO,
            };
        };
        // The tick after the last tick which should be included in stats
        let stop_tick = duration_to_ticks_floor(time) + Count::ONE;
        let max_dmg_abs = breachers.iter().map(|v| v.absolute_max).max().unwrap();
        let max_dmg_rel = breachers.iter().map(|v| v.relative_max).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage on every tick, no complex
        // calcs needed
        if breachers
            .iter()
            .any(|v| v.absolute_max >= max_dmg_abs && v.ticks.is_permanent())
            && breachers
                .iter()
                .any(|v| v.relative_max >= max_dmg_rel && v.ticks.is_permanent())
        {
            return StatDmgEntryBreacher {
                absolute_max: max_dmg_abs * stop_tick.into_pvalue() / time * PValue::SERVER_TICK_HZ,
                relative_max: max_dmg_rel.into_pvalue() * stop_tick.into_pvalue() / time * PValue::SERVER_TICK_HZ,
            };
        }
        // How many ticks does a loop take
        let loop_tick_count = breachers
            .iter()
            .map(|v| v.ticks.get_loop_len())
            .reduce(Count::lcm_saturating)
            .unwrap();
        let max_delay_tick = breachers.iter().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        let (dmg_abs, dmg_rel) = Self::get_dmg_sums(breachers, |tracked| {
            add_max_ticks_until(tracked, stop_tick, max_delay_tick, loop_tick_count)
        });
        StatDmgEntryBreacher {
            absolute_max: dmg_abs / time * PValue::SERVER_TICK_HZ,
            relative_max: dmg_rel / time * PValue::SERVER_TICK_HZ,
        }
    }
    fn get_volley(breachers: &[BreacherData]) -> StatDmgEntryBreacher {
        let mut volley = StatDmgEntryBreacher {
            absolute_max: PValue::ZERO,
            relative_max: PValue::ZERO,
        };
        if breachers.is_empty() {
            return volley;
        };
        for entry in breachers.iter() {
            volley.absolute_max = volley.absolute_max.max(entry.absolute_max);
            volley.relative_max = volley.relative_max.max(entry.relative_max.into_pvalue());
        }
        volley
    }
    fn get_volley_by_time(breachers: &[BreacherData], time: PValue) -> StatDmgEntryBreacher {
        let mut volley = StatDmgEntryBreacher {
            absolute_max: PValue::ZERO,
            relative_max: PValue::ZERO,
        };
        if breachers.is_empty() {
            return volley;
        };
        for entry in breachers.iter() {
            if time < ticks_to_duration(entry.ticks.get_initial_delay()) {
                continue;
            }
            volley.absolute_max = volley.absolute_max.max(entry.absolute_max);
            volley.relative_max = volley.relative_max.max(entry.relative_max.into_pvalue());
        }
        volley
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Applied accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast::stats::dmg) struct AppliedBreacherData {
    dmg: PValue,
    ticks: AggrBreacherTicks,
}

impl TickedBreacher for AppliedBreacherData {
    fn get_ticks(&self) -> &AggrBreacherTicks {
        &self.ticks
    }
}

pub(in crate::svc::vast::stats::dmg) struct AppliedBreacherAccum {
    data: BreacherGroups<AppliedBreacherData>,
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
    // Sum of the highest damage over ticks the function counts
    fn get_dmg_sum<F>(breachers: &[AppliedBreacherData], count_ticks: F) -> PValue
    where
        F: Fn(&mut [TrackedBreacher<AppliedBreacherData>]),
    {
        let mut breachers = TrackedBreacher::track(breachers);
        sort_tracked(&mut breachers, |v| v.dmg);
        count_ticks(&mut breachers);
        breachers
            .iter()
            .map(|v| v.breacher.dmg * v.max_ticks.into_pvalue())
            .sum()
    }
}
impl BreacherAccum for AppliedBreacherAccum {
    type Dmg = PValue;
    type Breacher = AppliedBreacherData;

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
        // Breachers with the same damage ticks act as one with the highest damage among them
        self.data.add(AppliedBreacherData { dmg: applied, ticks }, |group| {
            group.dmg = group.dmg.max(applied);
        });
    }
    fn into_breachers(self) -> Vec<AppliedBreacherData> {
        let mut breachers = self.data.into_groups();
        remove_dominated(&mut breachers, |v| (&v.ticks, v.dmg, PValue::ZERO));
        breachers
    }
    fn get_dps(breachers: &[AppliedBreacherData]) -> PValue {
        if breachers.is_empty() {
            return PValue::ZERO;
        };
        let max_dmg = breachers.iter().map(|v| v.dmg).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage without downtime, no
        // complex calcs needed
        for accum_entry in breachers.iter() {
            if accum_entry.dmg >= max_dmg && matches!(accum_entry.ticks, AggrBreacherTicks::Infinite(..)) {
                return accum_entry.dmg * PValue::SERVER_TICK_HZ;
            }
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
        let loop_dmg = Self::get_dmg_sum(breachers, |tracked| add_max_ticks(tracked, loop_range));
        loop_dmg / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ
    }
    fn get_dps_by_time(breachers: &[AppliedBreacherData], time: PValue) -> PValue {
        if breachers.is_empty() {
            return PValue::ZERO;
        };
        // The tick after the last tick which should be included in stats
        let stop_tick = duration_to_ticks_floor(time) + Count::ONE;
        let max_dmg = breachers.iter().map(|v| v.dmg).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage on every tick, no complex
        // calcs needed
        if breachers.iter().any(|v| v.dmg >= max_dmg && v.ticks.is_permanent()) {
            return max_dmg * stop_tick.into_pvalue() / time;
        }
        // How many ticks does a loop take
        let loop_tick_count = breachers
            .iter()
            .map(|v| v.ticks.get_loop_len())
            .reduce(Count::lcm_saturating)
            .unwrap();
        let max_delay_tick = breachers.iter().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        let total_dmg = Self::get_dmg_sum(breachers, |tracked| {
            add_max_ticks_until(tracked, stop_tick, max_delay_tick, loop_tick_count)
        });
        total_dmg / time
    }
    fn get_volley(breachers: &[AppliedBreacherData]) -> PValue {
        breachers.iter().map(|v| v.dmg).max().unwrap_or(PValue::ZERO)
    }
    fn get_volley_by_time(breachers: &[AppliedBreacherData], time: PValue) -> PValue {
        breachers
            .iter()
            .filter_map(|v| match time >= ticks_to_duration(v.ticks.get_initial_delay()) {
                true => Some(v.dmg),
                false => None,
            })
            .max()
            .unwrap_or(PValue::ZERO)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Shared logic
////////////////////////////////////////////////////////////////////////////////////////////////////
trait TickedBreacher {
    fn get_ticks(&self) -> &AggrBreacherTicks;
}

// Breachers grouped by their damage ticks, one entry per group
struct BreacherGroups<T> {
    groups: Vec<T>,
    // Positions of the groups by damage ticks. Filled only when there are more groups than a scan
    // handles
    index: RMap<AggrBreacherTicks, usize>,
}
impl<T> BreacherGroups<T>
where
    T: TickedBreacher,
{
    const SCAN_LIMIT: usize = 8;

    fn new() -> Self {
        Self {
            groups: Vec::new(),
            index: RMap::new(),
        }
    }
    /// Add a breacher as a new group, or merge it into the group with the same damage ticks.
    fn add<F>(&mut self, breacher: T, merge: F)
    where
        F: FnOnce(&mut T),
    {
        let position = match self.groups.len() > Self::SCAN_LIMIT {
            true => self.index.get(breacher.get_ticks()).copied(),
            false => self
                .groups
                .iter()
                .position(|group| group.get_ticks() == breacher.get_ticks()),
        };
        match position {
            Some(position) => merge(&mut self.groups[position]),
            None => {
                self.groups.push(breacher);
                let position = self.groups.len() - 1;
                match position {
                    // The first group past the limit, from now on all of them are indexed
                    Self::SCAN_LIMIT => self.index.extend(
                        self.groups
                            .iter()
                            .enumerate()
                            .map(|(position, group)| (*group.get_ticks(), position)),
                    ),
                    _ if position > Self::SCAN_LIMIT => {
                        self.index.insert(*self.groups[position].get_ticks(), position);
                    }
                    _ => (),
                }
            }
        }
    }
    fn into_groups(self) -> Vec<T> {
        self.groups
    }
}

/// Remove breachers which never set a maximum, because some breachers which have no downtime and
/// start no later have values at least as high (it can be one such breacher for each value).
fn remove_dominated<T, F>(breachers: &mut Vec<T>, get_info: F)
where
    F: Fn(&T) -> (&AggrBreacherTicks, PValue, PValue),
{
    if breachers.len() < 2 {
        return;
    }
    // Breachers with no downtime by the tick they start on, each with the highest values among
    // those which start no later
    let mut steps = breachers
        .iter()
        .filter_map(|breacher| match get_info(breacher) {
            (AggrBreacherTicks::Infinite(ticks), value1, value2) => Some((ticks.initial_delay, value1, value2)),
            _ => None,
        })
        .collect_vec();
    if steps.is_empty() {
        return;
    }
    steps.sort_unstable_by_key(|&(delay, ..)| delay);
    for i in 1..steps.len() {
        steps[i].1 = steps[i].1.max(steps[i - 1].1);
        steps[i].2 = steps[i].2.max(steps[i - 1].2);
    }
    breachers.retain(|breacher| {
        let (ticks, value1, value2) = get_info(breacher);
        let delay = ticks.get_initial_delay();
        // A breacher with no downtime is compared with those which start earlier; no other one
        // starts on the same tick, since breachers with the same damage ticks are kept as one
        let covering_count = match ticks {
            AggrBreacherTicks::Infinite(..) => steps.partition_point(|&(step_delay, ..)| step_delay < delay),
            _ => steps.partition_point(|&(step_delay, ..)| step_delay <= delay),
        };
        match covering_count {
            0 => true,
            _ => {
                let (_, max1, max2) = steps[covering_count - 1];
                value1 > max1 || value2 > max2
            }
        }
    });
}

struct TrackedBreacher<'a, T> {
    breacher: &'a T,
    // What breachers are sorted by, kept here so that a comparison does not go to the breachers:
    // the value of the current order, and length of the longest damage range
    value: PValue,
    max_dmg_range_len: Count,
    // The one the tick the breacher was last checked on belongs to, or the first one after it
    dmg_range: TickRange,
    // Count of ticks on which the breacher is the strongest of those which deal damage
    max_ticks: Count,
}
impl<'a, T> TrackedBreacher<'a, T>
where
    T: TickedBreacher,
{
    fn track(breachers: &'a [T]) -> Vec<Self> {
        breachers
            .iter()
            .map(|breacher| Self {
                breacher,
                value: PValue::ZERO,
                max_dmg_range_len: breacher.get_ticks().get_max_dmg_range_len(),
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
fn sort_tracked<T, F>(breachers: &mut [TrackedBreacher<T>], get_value: F)
where
    F: Fn(&T) -> PValue,
{
    for tracked in breachers.iter_mut() {
        tracked.value = get_value(tracked.breacher);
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
fn add_max_ticks<T>(breachers: &mut [TrackedBreacher<T>], tick_range: TickRange)
where
    T: TickedBreacher,
{
    let mut tick = tick_range.start;
    while tick < tick_range.end {
        // The strongest breacher which deals damage on the tick stays the strongest one until it
        // stops, or until a stronger one starts. Weaker ones change nothing meanwhile and are not
        // checked
        let mut segment_end = tick_range.end;
        for tracked in breachers.iter_mut() {
            if tracked.dmg_range.end <= tick {
                tracked.dmg_range = tracked.breacher.get_ticks().get_dmg_range(tick);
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
fn add_max_ticks_until<T>(
    breachers: &mut [TrackedBreacher<T>],
    stop_tick: Count,
    max_delay_tick: Count,
    loop_tick_count: Count,
) where
    T: TickedBreacher,
{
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
