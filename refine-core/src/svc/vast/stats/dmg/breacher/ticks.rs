use crate::Count;

// Has [start, end) meaning in context of breacher calculations
#[derive(Copy, Clone)]
pub(super) struct TickRange {
    pub(super) start: Count,
    pub(super) end: Count,
}
impl TickRange {
    // Damage range which is over by any tick
    pub(super) const PAST: Self = Self {
        start: Count::ZERO,
        end: Count::ZERO,
    };
    // Damage range of a breacher which deals no damage
    const NEVER: Self = Self {
        start: Count::MAX,
        end: Count::MAX,
    };
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) enum AggrBreacherTicks {
    Infinite(AbtInfinite),
    CycleSimple(AbtCycleSimple),
    CycleComplex(AbtCycleComplex),
}
impl AggrBreacherTicks {
    pub(super) fn get_initial_delay(&self) -> Count {
        match self {
            Self::Infinite(inner) => inner.get_initial_delay(),
            Self::CycleSimple(inner) => inner.get_initial_delay(),
            Self::CycleComplex(inner) => inner.get_initial_delay(),
        }
    }
    pub(super) fn get_loop_len(&self) -> Count {
        match self {
            Self::Infinite(inner) => inner.get_loop_len(),
            Self::CycleSimple(inner) => inner.get_loop_len(),
            Self::CycleComplex(inner) => inner.get_loop_len(),
        }
    }
    /// Checks if damage occurs on every tick, from the very first one.
    pub(super) fn is_permanent(&self) -> bool {
        match self {
            Self::Infinite(inner) => inner.initial_delay == Count::ZERO,
            _ => false,
        }
    }
    /// Returns length of the longest damage range (range where damage occurs every tick).
    pub(super) fn get_max_dmg_range_len(&self) -> Count {
        match self {
            Self::Infinite(..) => Count::MAX,
            Self::CycleSimple(inner) => inner.cycle_dmg,
            Self::CycleComplex(inner) => inner.cycle_p1_dmg.max(inner.cycle_p2_dmg),
        }
    }
    /// Returns damage range (range where damage occurs every tick) the tick belongs to, or the
    /// first one after the tick, if the tick is not in any.
    pub(super) fn get_dmg_range(&self, tick: Count) -> TickRange {
        match self {
            Self::Infinite(inner) => inner.get_dmg_range(),
            Self::CycleSimple(inner) => inner.get_dmg_range(tick),
            Self::CycleComplex(inner) => inner.get_dmg_range(tick),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Cycle: infinite damage ticks
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AbtInfinite {
    pub(super) initial_delay: Count,
}
impl AbtInfinite {
    fn get_initial_delay(self) -> Count {
        self.initial_delay
    }
    fn get_loop_len(self) -> Count {
        Count::ONE
    }
    fn get_dmg_range(self) -> TickRange {
        TickRange {
            start: self.initial_delay,
            end: Count::MAX,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Cycle:
// - damage ticks
// - gap ticks
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AbtCycleSimple {
    pub(super) initial_delay: Count,
    pub(super) cycle_dmg: Count,
    pub(super) cycle_total: Count,
}
impl AbtCycleSimple {
    fn get_initial_delay(&self) -> Count {
        self.initial_delay
    }
    fn get_loop_len(&self) -> Count {
        self.cycle_total
    }
    fn get_dmg_range(&self, tick: Count) -> TickRange {
        if self.cycle_dmg == Count::ZERO {
            return TickRange::NEVER;
        }
        // The first cycle whose damage ticks are not over by the tick. For a tick in the gap of a
        // cycle it is the next one
        let first_dmg_end = self.initial_delay + self.cycle_dmg;
        let cycle_index = match tick < first_dmg_end {
            true => Count::ZERO,
            false => (tick - first_dmg_end) / self.cycle_total + Count::ONE,
        };
        let cycle_start = self.initial_delay + self.cycle_total * cycle_index;
        TickRange {
            start: cycle_start,
            end: cycle_start + self.cycle_dmg,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Cycle:
// - repeated N times:
//   - damage ticks
//   - gap ticks
// - damage ticks
// - gap ticks
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AbtCycleComplex {
    pub(super) initial_delay: Count,
    pub(super) cycle_p1_dmg: Count,
    pub(super) cycle_p1_total: Count,
    pub(super) cycle_p1_repeats: Count,
    pub(super) cycle_p2_dmg: Count,
    pub(super) cycle_p2_total: Count,
}
impl AbtCycleComplex {
    fn get_initial_delay(&self) -> Count {
        self.initial_delay
    }
    fn get_loop_len(&self) -> Count {
        self.cycle_p1_total * self.cycle_p1_repeats + self.cycle_p2_total
    }
    fn get_dmg_range(&self, tick: Count) -> TickRange {
        let p1_has_dmg =
            self.cycle_p1_total > Count::ZERO && self.cycle_p1_dmg > Count::ZERO && self.cycle_p1_repeats > Count::ZERO;
        let p2_has_dmg = self.cycle_p2_dmg > Count::ZERO;
        if !p1_has_dmg && !p2_has_dmg {
            return TickRange::NEVER;
        }
        let p1_total_ticks = self.cycle_p1_total * self.cycle_p1_repeats;
        let loop_total_ticks = p1_total_ticks + self.cycle_p2_total;
        // Start of the loop the tick belongs to, and position of the tick within it. Ticks of the
        // delay are taken as the start of the first loop
        let (mut loop_start, loop_tick) = match tick > self.initial_delay {
            true => {
                let loop_tick = (tick - self.initial_delay) % loop_total_ticks;
                (tick - loop_tick, loop_tick)
            }
            false => (self.initial_delay, Count::ZERO),
        };
        // Part 1 - limited
        if p1_has_dmg {
            // The first cycle of the part whose damage ticks are not over by the tick, found the
            // same way as for the simple cycle. If the part has no such cycle, the tick is past all
            // its damage
            let cycle_index = match loop_tick < self.cycle_p1_dmg {
                true => Count::ZERO,
                false => (loop_tick - self.cycle_p1_dmg) / self.cycle_p1_total + Count::ONE,
            };
            if cycle_index < self.cycle_p1_repeats {
                let cycle_start = loop_start + self.cycle_p1_total * cycle_index;
                return TickRange {
                    start: cycle_start,
                    end: cycle_start + self.cycle_p1_dmg,
                };
            }
        }
        // Part 2 - single. Its damage ticks start right after the cycles of part 1, and the range
        // is theirs unless they are over by the tick too
        if p2_has_dmg && loop_tick < p1_total_ticks + self.cycle_p2_dmg {
            let p2_start = loop_start + p1_total_ticks;
            return TickRange {
                start: p2_start,
                end: p2_start + self.cycle_p2_dmg,
            };
        }
        // Damage of this loop is over, the next range is the first one of the next loop
        loop_start += loop_total_ticks;
        match p1_has_dmg {
            true => TickRange {
                start: loop_start,
                end: loop_start + self.cycle_p1_dmg,
            },
            false => {
                let p2_start = loop_start + p1_total_ticks;
                TickRange {
                    start: p2_start,
                    end: p2_start + self.cycle_p2_dmg,
                }
            }
        }
    }
}
