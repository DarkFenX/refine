//! Most of combinatorial math is defined here.
//!
//! Indices in this module are laid out like this:
//! - 0: empty slot;
//! - \[1, unlimited_max\]: unlimited modules;
//! - (unlimited_max, max\]: mutated modules, grouped by mutated type.

/// Counts of combinations of candidates for the slots, used to start a combination at an index.
pub(in crate::api::fit::opt_dmg) struct SlotCombinationCounts {
    // Indices:
    // - 0: empty slot
    // - [1, unlimited_max]: unlimited modules
    // - (unlimited_max, max]: mutated modules, grouped by mutated type
    unlimited_max: u16,
    max: u16,
    slot_count: usize,
    // An array, which is used to answer question "if r slots are left to fill, and every value in
    // them must be at least v, how many valid ways is there?".
    //
    // It actually is a flattened table:
    // - rows: v, the lowest value allowed in the slots-to-fill;
    // - columns: r, how many slots left, from 0 to slot_count;
    // - cells: count of non-decreasing sequences of length r that use only values >= v and follow
    //   the repeat rule (any count of repeats of unlimited modules, max 1 of mutated).
    counts: Vec<u64>,
}
impl SlotCombinationCounts {
    /// Counts, or nothing if the total count does not fit.
    pub(in crate::api::fit::opt_dmg) fn try_make(
        unlimited_count: usize,
        mutated_count: usize,
        slot_count: usize,
    ) -> Option<Self> {
        // Highest value stays below the type's max, so that the value after it is representable
        let max = u16::try_from(unlimited_count + mutated_count)
            .ok()
            .filter(|&max| max < u16::MAX)?;
        let unlimited_max = unlimited_count as u16;
        let width = slot_count + 1;
        let mut counts: Vec<u64> = Vec::new();
        // Each row reads the row of the next higher value, so rows go from the highest value down,
        // and are pushed in that order so that an overflowing table stops growing early
        for v in (0..=max).rev() {
            // Row of the next value, empty for the highest value
            let next_row = counts.len().saturating_sub(width);
            for r in 0..width {
                let count = match r {
                    // Only one way to fill nothing
                    0 => 1,
                    _ => {
                        // Sequences without the value, then sequences starting with it
                        let without = match v < max {
                            true => counts[next_row + r],
                            false => 0,
                        };
                        let with = match v <= unlimited_max {
                            true => counts[counts.len() - 1],
                            false if v < max => counts[next_row + r - 1],
                            false => u64::from(r == 1),
                        };
                        // Total count is not lower than any of the partial counts, since a shorter
                        // sequence of non-empty values can be padded with empty slots in front
                        without.checked_add(with)?
                    }
                };
                counts.push(count);
            }
        }
        Some(Self {
            max,
            unlimited_max,
            slot_count,
            counts,
        })
    }
    pub(in crate::api::fit::opt_dmg) fn total(&self) -> u64 {
        self.get(0, self.slot_count)
    }
    fn get(&self, value: u16, remaining: usize) -> u64 {
        match value > self.max {
            true => u64::from(remaining == 0),
            false => self.counts[usize::from(self.max - value) * (self.slot_count + 1) + remaining],
        }
    }
}

/// Values of candidates, one per free slot, in lexicographic order of non-decreasing sequences.
pub(in crate::api::fit::opt_dmg) struct SlotCombination {
    unlimited_max: u16,
    max: u16,
    values: Vec<u16>,
}
impl SlotCombination {
    /// Initialize combination at the given index.
    ///
    /// The index must be below the total combination count.
    pub(in crate::api::fit::opt_dmg) fn from_index(counts: &SlotCombinationCounts, mut index: u64) -> Self {
        let mut values = Vec::with_capacity(counts.slot_count);
        let mut value = 0u16;
        for pos in 0..counts.slot_count {
            let rest = counts.slot_count - pos - 1;
            loop {
                // Sequences with this value at this position continue with values not lower, or
                // higher if this one can not repeat
                let count = counts.get(next_min(value, counts.unlimited_max), rest);
                if index < count {
                    break;
                }
                index -= count;
                value += 1;
            }
            values.push(value);
            value = next_min(value, counts.unlimited_max);
        }
        Self {
            unlimited_max: counts.unlimited_max,
            max: counts.max,
            values,
        }
    }
    /// Step to the next combination.
    ///
    /// Returned bool tells if step was successful, or last combination has been tried.
    pub(in crate::api::fit::opt_dmg) fn advance(&mut self) -> bool {
        let len = self.values.len();
        for pos in (0..len).rev() {
            if self.values[pos] >= self.max {
                continue;
            }
            let value = self.values[pos] + 1;
            // Smallest continuation: repeat the value if it can repeat, otherwise take the
            // following values, which have to exist
            let rest = len - pos - 1;
            if value > self.unlimited_max && usize::from(self.max - value) < rest {
                continue;
            }
            let mut fill = value;
            for v in self.values[pos..].iter_mut() {
                *v = fill;
                fill = next_min(fill, self.unlimited_max);
            }
            return true;
        }
        false
    }
    pub(in crate::api::fit::opt_dmg) fn values(&self) -> &[u16] {
        &self.values
    }
}

// Lowest value which can follow the given one
fn next_min(value: u16, unlimited_max: u16) -> u16 {
    match value <= unlimited_max {
        true => value,
        false => value + 1,
    }
}
