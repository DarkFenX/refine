/// Multiset of candidate indexes, one per free slot, in lexicographic order of non-decreasing
/// sequences. Index 0 stands for an empty slot.
pub(in crate::api::fit::opt_dmg) struct SlotCombination {
    values: Vec<u16>,
    max: u16,
}
impl SlotCombination {
    /// Count of combinations of candidates for the slots, or nothing if it does not fit.
    pub(in crate::api::fit::opt_dmg) fn count(candidate_count: usize, slot_count: usize) -> Option<u64> {
        binomial(candidate_count + slot_count, slot_count)
    }
    /// Initialize combination at the given index.
    ///
    /// The index must be below the total combination count.
    pub(in crate::api::fit::opt_dmg) fn from_index(candidate_count: usize, slot_count: usize, mut index: u64) -> Self {
        let max = candidate_count as u16;
        let mut values = Vec::with_capacity(slot_count);
        let mut value = 0u16;
        for pos in 0..slot_count {
            let rest = slot_count - pos - 1;
            loop {
                // Sequences with this value at this position continue with values not lower
                let count = binomial(usize::from(max - value) + rest, rest).unwrap_or(u64::MAX);
                if index < count {
                    break;
                }
                index -= count;
                value += 1;
            }
            values.push(value);
        }
        Self { values, max }
    }
    /// Step to the next combination.
    ///
    /// Returned bool tells if step was successful, or last combination has been tried.
    pub(in crate::api::fit::opt_dmg) fn advance(&mut self) -> bool {
        let Some(pos) = self.values.iter().rposition(|&v| v < self.max) else {
            return false;
        };
        let value = self.values[pos] + 1;
        for v in self.values[pos..].iter_mut() {
            *v = value;
        }
        true
    }
    pub(in crate::api::fit::opt_dmg) fn values(&self) -> &[u16] {
        &self.values
    }
}

fn binomial(n: usize, k: usize) -> Option<u64> {
    let k = k.min(n - k);
    let mut result: u128 = 1;
    for i in 0..k {
        result = result * (n - i) as u128 / (i + 1) as u128;
        if result > u64::MAX as u128 {
            return None;
        }
    }
    Some(result as u64)
}
