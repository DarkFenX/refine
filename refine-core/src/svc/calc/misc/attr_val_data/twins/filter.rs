use std::collections::hash_map::Entry;

use super::key::TwinKind;
use crate::{
    ad::AItemId,
    ud::{UFitId, UItem},
    util::RMap,
};

/// Counts items by fit, kind and type, to tell cheaply that an item has no twins.
///
/// Counts which drop to zero are kept, so that items which are added and removed repeatedly do not
/// slow everything down. Once there are too many, they are cleaned up.
#[derive(Clone)]
pub(in crate::svc::calc::misc::attr_val_data) struct TwinFilter {
    // Indexed by position; the first one is for items which never have twins, and is always zero
    counts: Vec<u32>,
    positions: RMap<TwinFilterKey, TwinFilterPosition>,
    free_positions: Vec<TwinFilterPosition>,
    zero_count: usize,
}
impl TwinFilter {
    pub(in crate::svc::calc::misc::attr_val_data) fn new() -> Self {
        Self {
            counts: vec![0],
            positions: RMap::new(),
            free_positions: Vec::new(),
            zero_count: 0,
        }
    }
    // Query methods
    #[inline(always)]
    pub(super) fn has_same_type_items(&self, position: TwinFilterPosition) -> bool {
        self.counts[position.index()] > 1
    }
    // Modification methods
    pub(super) fn add(&mut self, item: &UItem) -> TwinFilterPosition {
        let Some(key) = TwinFilterKey::try_from_item(item) else {
            return TwinFilterPosition::NONE;
        };
        match self.positions.entry(key) {
            Entry::Occupied(entry) => {
                let position = *entry.get();
                let count = &mut self.counts[position.index()];
                if *count == 0 {
                    self.zero_count -= 1;
                }
                *count += 1;
                position
            }
            Entry::Vacant(entry) => {
                let position = match self.free_positions.pop() {
                    Some(position) => {
                        self.counts[position.index()] = 1;
                        position
                    }
                    None => {
                        self.counts.push(1);
                        TwinFilterPosition::from_index(self.counts.len() - 1)
                    }
                };
                entry.insert(position);
                position
            }
        }
    }
    pub(super) fn remove(&mut self, position: TwinFilterPosition) {
        if position == TwinFilterPosition::NONE {
            return;
        }
        let count = &mut self.counts[position.index()];
        *count -= 1;
        if *count == 0 {
            self.zero_count += 1;
            // Clean zeros up when there are too many
            if self.zero_count > 8192 && self.zero_count * 2 > self.positions.len() {
                self.cleanup();
            }
        }
    }
    // Private methods
    #[cold]
    #[inline(never)]
    fn cleanup(&mut self) {
        let counts = &self.counts;
        let free_positions = &mut self.free_positions;
        self.positions.retain(|_, position| {
            if counts[position.index()] == 0 {
                free_positions.push(*position);
                return false;
            }
            true
        });
        self.zero_count = 0;
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(super) struct TwinFilterPosition(u32);
impl TwinFilterPosition {
    /// Value reserved for items which can't have twins (e.g. not eligible item types, mutated
    /// items, and so on).
    pub(super) const NONE: Self = Self(0);
    fn from_index(index: usize) -> Self {
        Self(index as u32)
    }
    fn index(self) -> usize {
        self.0 as usize
    }
}

// Fit, kind and type never change while an item is loaded
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct TwinFilterKey {
    fit_uid: UFitId,
    kind: TwinKind,
    type_aid: AItemId,
}
impl TwinFilterKey {
    fn try_from_item(item: &UItem) -> Option<Self> {
        // Mutated items never have twins
        if item.get_mutation_data().is_some() {
            return None;
        }
        Some(Self {
            fit_uid: item.get_fit_uid()?,
            kind: TwinKind::try_from_item(item)?,
            type_aid: item.get_rendered_type_aid(),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::dbg::DebugResult;

    impl TwinFilter {
        /// Takes all loaded items with their positions.
        pub(in crate::svc::calc::misc::attr_val_data::twins) fn consistency_check<'a>(
            &self,
            items: impl Iterator<Item = (&'a UItem, TwinFilterPosition)>,
        ) -> DebugResult {
            let mut counts = vec![0; self.counts.len()];
            for (item, position) in items {
                if position.index() >= counts.len() {
                    return Err(Default::default());
                }
                match TwinFilterKey::try_from_item(item) {
                    Some(key) => {
                        if position == TwinFilterPosition::NONE || self.positions.get(&key) != Some(&position) {
                            return Err(Default::default());
                        }
                        counts[position.index()] += 1;
                    }
                    None => {
                        if position != TwinFilterPosition::NONE {
                            return Err(Default::default());
                        }
                    }
                }
            }
            if counts != self.counts || self.positions.len() + self.free_positions.len() + 1 != self.counts.len() {
                return Err(Default::default());
            }
            let mapped_zero_count = self
                .positions
                .values()
                .filter(|position| counts.get(position.index()) == Some(&0))
                .count();
            if mapped_zero_count != self.zero_count {
                return Err(Default::default());
            }
            for position in self.free_positions.iter() {
                if position.index() >= counts.len() || counts[position.index()] != 0 {
                    return Err(Default::default());
                }
            }
            Ok(())
        }
    }
}
