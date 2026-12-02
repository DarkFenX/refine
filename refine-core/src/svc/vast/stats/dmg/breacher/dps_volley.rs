use super::{
    groups::{BreacherData, raise_values},
    shared::{duration_to_ticks_floor, ticks_to_duration},
    sweep::BreacherSweep,
    ticks::AggrBreacherTicks,
};
use crate::{
    Count, PValue,
    def::SERVER_TICK_HZ,
    stats::{StatTime, StatTimeOptions},
};

const TICKS_LIMIT: Count = Count::from_f64_rounded(StatTime::MAX.into_f64()) * Count::from_u32(SERVER_TICK_HZ as u32);

/// Dps and volley for each value.
pub(super) fn get_dps_and_volley<const N: usize>(
    breachers: &[BreacherData<N>],
    time_options: StatTimeOptions,
) -> ([PValue; N], [PValue; N]) {
    // Only a simulation can be limited by time. The time is found before stats are calculated
    // to have one call of each function below, which lets the compiler inline them
    let time = match time_options {
        StatTimeOptions::Burst(..) => None,
        StatTimeOptions::Sim(sim_options) => sim_options.time.map(|v| v.into_pvalue()),
    };
    match time {
        Some(time) if time > PValue::ZERO => (get_dps_by_time(breachers, time), get_volley_by_time(breachers, time)),
        _ => (get_dps(breachers), get_volley(breachers)),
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
    let (loop_dmg_sums, loop_tick_count) = BreacherSweep::new(breachers).get_loop_dmg_sums(TICKS_LIMIT);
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
    let dmg_sums = BreacherSweep::new(breachers).get_dmg_sums_until(stop_tick);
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
