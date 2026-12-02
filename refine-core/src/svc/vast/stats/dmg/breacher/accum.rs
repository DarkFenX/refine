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

use std::collections::hash_map::Entry;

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

    fn add(
        &mut self,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uid: UItemId,
        effect: &REffect,
        cseq: &CycleSeq<CycleDataFull, CSeqHardDtFull>,
        ospec: &REffectProjOpcSpec<NEffectBreacherOutputGetter>,
    );
    fn get_dps(&self) -> Self::Dmg;
    fn get_dps_by_time(&self, time: PValue) -> Self::Dmg;
    fn get_volley(&self) -> Self::Dmg;
    fn get_volley_by_time(&self, time: PValue) -> Self::Dmg;
    fn get_dps_and_volley(&self, time_options: StatTimeOptions) -> (Self::Dmg, Self::Dmg) {
        match time_options {
            StatTimeOptions::Burst(..) => (self.get_dps(), self.get_volley()),
            StatTimeOptions::Sim(sim_options) => match sim_options.time.map(|v| v.into_pvalue()) {
                Some(time) if time > PValue::ZERO => (self.get_dps_by_time(time), self.get_volley_by_time(time)),
                _ => (self.get_dps(), self.get_volley()),
            },
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Regular accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct BreacherData {
    absolute_max: PValue,
    relative_max: UnitInterval,
    ticks: AggrBreacherTicks,
}
impl BreacherData {
    fn dominates(&self, other: &Self) -> bool {
        self.absolute_max >= other.absolute_max
            && self.relative_max >= other.relative_max
            && self.ticks.covers(&other.ticks)
    }
}

pub(in crate::svc::vast::stats::dmg) struct RegularBreacherAccum {
    data: RMap<BreacherData, Count>,
}
impl RegularBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new() -> Self {
        Self { data: RMap::new() }
    }
    fn get_dmg_for_tick_range(&self, tick_range: TickRange) -> (PValue, PValue) {
        let mut dmg_abs = PValue::ZERO;
        let mut dmg_rel = PValue::ZERO;
        call_for_dmg_segments(
            self.data.keys().map(|breacher| (breacher, &breacher.ticks)),
            tick_range,
            (PValue::ZERO, UnitInterval::ZERO),
            |(max_abs, max_rel), breacher| (max_abs.max(breacher.absolute_max), max_rel.max(breacher.relative_max)),
            |(max_abs, max_rel), segment_ticks| {
                let segment_ticks = segment_ticks.into_pvalue();
                dmg_abs += max_abs * segment_ticks;
                dmg_rel += max_rel.into_pvalue() * segment_ticks;
            },
        );
        (dmg_abs, dmg_rel)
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
        let accum_entry = BreacherData {
            absolute_max: output.get_instance().absolute_max,
            relative_max: output.get_instance().relative_max,
            ticks,
        };
        // Breachers which never set the maximum are left out, which keeps the common loop short
        if self.data.keys().any(|other| other.dominates(&accum_entry)) {
            return;
        }
        self.data.retain(|other, _| !accum_entry.dominates(other));
        match self.data.entry(accum_entry) {
            Entry::Occupied(..) => (),
            Entry::Vacant(entry) => {
                entry.insert(accum_entry.ticks.get_loop_len());
            }
        }
    }
    fn get_dps(&self) -> StatDmgEntryBreacher {
        if self.data.is_empty() {
            return StatDmgEntryBreacher {
                absolute_max: PValue::ZERO,
                relative_max: PValue::ZERO,
            };
        };
        let max_dmg_abs = self.data.keys().map(|v| v.absolute_max).max().unwrap();
        let max_dmg_rel = self.data.keys().map(|v| v.relative_max).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage without downtime, no
        // complex calcs needed
        if self
            .data
            .keys()
            .any(|v| v.absolute_max >= max_dmg_abs && matches!(v.ticks, AggrBreacherTicks::Infinite(..)))
            && self
                .data
                .keys()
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
        let loop_tick_count = self
            .data
            .values()
            .copied()
            .reduce(Count::lcm_saturating)
            .unwrap()
            .min(TICKS_LIMIT);
        let max_delay_tick = self.data.keys().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        let (loop_dmg_abs, loop_dmg_rel) = self.get_dmg_for_tick_range(TickRange {
            start: max_delay_tick,
            end: max_delay_tick + loop_tick_count,
        });
        StatDmgEntryBreacher {
            absolute_max: loop_dmg_abs / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ,
            relative_max: loop_dmg_rel / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ,
        }
    }
    fn get_dps_by_time(&self, time: PValue) -> StatDmgEntryBreacher {
        let mut dmg = StatDmgEntryBreacher {
            absolute_max: PValue::ZERO,
            relative_max: PValue::ZERO,
        };
        if self.data.is_empty() {
            return dmg;
        };
        // The tick after the last tick which should be included in stats
        let stop_tick = duration_to_ticks_floor(time) + Count::ONE;
        // How many ticks does a loop take
        let loop_tick_count = self.data.values().copied().reduce(Count::lcm_saturating).unwrap();
        let max_delay_tick = self.data.keys().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        // Loops start only after longest starting delay is done
        let full_loops = match stop_tick > max_delay_tick {
            true => (stop_tick - max_delay_tick) / loop_tick_count,
            false => Count::ZERO,
        };
        // Record damage done before loops start
        let (early_dmg_abs, early_dmg_rel) = self.get_dmg_for_tick_range(TickRange {
            start: Count::ZERO,
            end: max_delay_tick.min(stop_tick),
        });
        dmg.absolute_max += early_dmg_abs;
        dmg.relative_max += early_dmg_rel;
        // Record damage done during loops
        if full_loops > Count::ZERO {
            let (loop_dmg_abs, loop_dmg_rel) = self.get_dmg_for_tick_range(TickRange {
                start: max_delay_tick,
                end: max_delay_tick + loop_tick_count,
            });
            dmg.absolute_max += loop_dmg_abs * full_loops.into_pvalue();
            dmg.relative_max += loop_dmg_rel * full_loops.into_pvalue();
        }
        // Record damage done after loops
        let loops_done_tick = max_delay_tick + loop_tick_count * full_loops;
        if stop_tick > loops_done_tick {
            let (late_dmg_abs, late_dmg_rel) = self.get_dmg_for_tick_range(TickRange {
                start: loops_done_tick,
                end: stop_tick,
            });
            dmg.absolute_max += late_dmg_abs;
            dmg.relative_max += late_dmg_rel;
        }
        StatDmgEntryBreacher {
            absolute_max: dmg.absolute_max / time * PValue::SERVER_TICK_HZ,
            relative_max: dmg.relative_max / time * PValue::SERVER_TICK_HZ,
        }
    }
    fn get_volley(&self) -> StatDmgEntryBreacher {
        let mut volley = StatDmgEntryBreacher {
            absolute_max: PValue::ZERO,
            relative_max: PValue::ZERO,
        };
        if self.data.is_empty() {
            return volley;
        };
        for entry in self.data.keys() {
            volley.absolute_max = volley.absolute_max.max(entry.absolute_max);
            volley.relative_max = volley.relative_max.max(entry.relative_max.into_pvalue());
        }
        volley
    }
    fn get_volley_by_time(&self, time: PValue) -> StatDmgEntryBreacher {
        let mut volley = StatDmgEntryBreacher {
            absolute_max: PValue::ZERO,
            relative_max: PValue::ZERO,
        };
        if self.data.is_empty() {
            return volley;
        };
        for entry in self.data.keys() {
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
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct AppliedBreacherData {
    dmg: PValue,
    ticks: AggrBreacherTicks,
}
impl AppliedBreacherData {
    fn dominates(&self, other: &Self) -> bool {
        self.dmg >= other.dmg && self.ticks.covers(&other.ticks)
    }
}

pub(in crate::svc::vast::stats::dmg) struct AppliedBreacherAccum {
    data: RMap<AppliedBreacherData, Count>,
    crit_options: StatCritOptions,
    projectee_uid: UItemId,
    // Read when the first breacher is added
    projectee_hp: Option<PValue>,
}
impl AppliedBreacherAccum {
    pub(in crate::svc::vast::stats::dmg) fn new(crit_options: StatCritOptions, projectee_uid: UItemId) -> Self {
        Self {
            data: RMap::new(),
            crit_options,
            projectee_uid,
            projectee_hp: None,
        }
    }
    fn get_dmg_for_tick_range(&self, tick_range: TickRange) -> PValue {
        let mut total_dmg = PValue::ZERO;
        call_for_dmg_segments(
            self.data.keys().map(|breacher| (breacher, &breacher.ticks)),
            tick_range,
            PValue::ZERO,
            |max_dmg, breacher| max_dmg.max(breacher.dmg),
            |max_dmg, segment_ticks| total_dmg += max_dmg * segment_ticks.into_pvalue(),
        );
        total_dmg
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
        let accum_entry = AppliedBreacherData { dmg: applied, ticks };
        // Breachers which never set the maximum are left out, which keeps the common loop short
        if self.data.keys().any(|other| other.dominates(&accum_entry)) {
            return;
        }
        self.data.retain(|other, _| !accum_entry.dominates(other));
        match self.data.entry(accum_entry) {
            Entry::Occupied(..) => (),
            Entry::Vacant(entry) => {
                entry.insert(accum_entry.ticks.get_loop_len());
            }
        }
    }
    fn get_dps(&self) -> PValue {
        if self.data.is_empty() {
            return PValue::ZERO;
        };
        let max_dmg = self.data.keys().map(|v| v.dmg).max().unwrap();
        // Shortcut - if breacher with max damage is applying its damage without downtime, no
        // complex calcs needed
        for accum_entry in self.data.keys() {
            if accum_entry.dmg >= max_dmg && matches!(accum_entry.ticks, AggrBreacherTicks::Infinite(..)) {
                return accum_entry.dmg * PValue::SERVER_TICK_HZ;
            }
        }
        // General solution is go tick-to-tick until items are looped, pick max for each tick, and
        // then calculate average. Total count of ticks we consider is limited by 1 day to avoid
        // excessively cpu-heavy configurations
        let loop_tick_count = self
            .data
            .values()
            .copied()
            .reduce(Count::lcm_saturating)
            .unwrap()
            .min(TICKS_LIMIT);
        let max_delay_tick = self.data.keys().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        let loop_dmg = self.get_dmg_for_tick_range(TickRange {
            start: max_delay_tick,
            end: max_delay_tick + loop_tick_count,
        });
        loop_dmg / loop_tick_count.into_pvalue() * PValue::SERVER_TICK_HZ
    }
    fn get_dps_by_time(&self, time: PValue) -> PValue {
        let mut total_dmg = PValue::ZERO;
        if self.data.is_empty() {
            return total_dmg;
        };
        // The tick after the last tick which should be included in stats
        let stop_tick = duration_to_ticks_floor(time) + Count::ONE;
        // How many ticks does a loop take
        let loop_tick_count = self.data.values().copied().reduce(Count::lcm_saturating).unwrap();
        let max_delay_tick = self.data.keys().map(|v| v.ticks.get_initial_delay()).max().unwrap();
        // Loops start only after longest starting delay is done
        let full_loops = match stop_tick > max_delay_tick {
            true => (stop_tick - max_delay_tick) / loop_tick_count,
            false => Count::ZERO,
        };
        // Record damage done before loops start
        total_dmg += self.get_dmg_for_tick_range(TickRange {
            start: Count::ZERO,
            end: max_delay_tick.min(stop_tick),
        });
        // Record damage done during loops
        if full_loops > Count::ZERO {
            let loop_dmg = self.get_dmg_for_tick_range(TickRange {
                start: max_delay_tick,
                end: max_delay_tick + loop_tick_count,
            });
            total_dmg += loop_dmg * full_loops.into_pvalue();
        }
        // Record damage done after loops
        let loops_done_tick = max_delay_tick + loop_tick_count * full_loops;
        if stop_tick > loops_done_tick {
            total_dmg += self.get_dmg_for_tick_range(TickRange {
                start: loops_done_tick,
                end: stop_tick,
            });
        }
        total_dmg / time
    }
    fn get_volley(&self) -> PValue {
        self.data.keys().map(|v| v.dmg).max().unwrap_or(PValue::ZERO)
    }
    fn get_volley_by_time(&self, time: PValue) -> PValue {
        self.data
            .keys()
            .filter_map(|v| match time >= ticks_to_duration(v.ticks.get_initial_delay()) {
                true => Some(v.dmg),
                false => None,
            })
            .max()
            .unwrap_or(PValue::ZERO)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Shared logic - ranges
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Split tick range into segments, where each segment has the same breachers dealing damage on
/// all of its ticks, and call a function for every segment.
///
/// The function receives count of ticks of a segment, and the max value of the breachers which
/// deal damage during it. The max value starts with `no_dmg`, and `pick_max` updates it for each
/// of those breachers.
fn call_for_dmg_segments<'a, T, M>(
    breachers: impl Iterator<Item = (&'a T, &'a AggrBreacherTicks)>,
    tick_range: TickRange,
    no_dmg: M,
    pick_max: impl Fn(M, &T) -> M,
    mut func: impl FnMut(M, Count),
) where
    T: 'a,
    M: Copy,
{
    if tick_range.start >= tick_range.end {
        return;
    }
    // Every breacher is tracked with its current damage range, which is the one the current tick
    // belongs to, or the first one after the tick
    let mut breachers = breachers
        .map(|(breacher, ticks)| (breacher, ticks, ticks.get_dmg_range(tick_range.start)))
        .collect_vec();
    let mut tick = tick_range.start;
    while tick < tick_range.end {
        // Segment ends where any breacher starts or stops dealing damage
        let mut segment_max = no_dmg;
        let mut segment_end = tick_range.end;
        for &(breacher, _, dmg_range) in breachers.iter() {
            match dmg_range.start <= tick {
                true => {
                    segment_max = pick_max(segment_max, breacher);
                    segment_end = segment_end.min(dmg_range.end);
                }
                false => segment_end = segment_end.min(dmg_range.start),
            }
        }
        func(segment_max, segment_end - tick);
        tick = segment_end;
        for (_, ticks, dmg_range) in breachers.iter_mut() {
            if dmg_range.end <= tick {
                *dmg_range = ticks.get_dmg_range(tick);
            }
        }
    }
}
