use super::attr::AttrEntry;
use crate::{
    ad::AAttrId,
    rd::RAttrId,
    svc::calc::{CalcAttrVals, ItemAttrPostproc},
    util::{DenseId, RMap},
};

const NO_ENTRY: u8 = u8::MAX;
const DENSE_ATTR_COUNT: usize = AAttrId::DENSE_ATTRS.len();

/// Calculated attribute values and registered postprocessors of an item.
///
/// Attributes which are (manually) selected due to supposedly often use are stored densely: their
/// entries are kept in a vector, and their positions in it are looked up by attribute ID. The rest
/// are stored in a map.
#[derive(Clone)]
pub(in crate::svc::calc) struct ItemAttrData {
    dense_positions: [u8; DENSE_ATTR_COUNT],
    dense_entries: Vec<(RAttrId, AttrEntry)>,
    sparse: RMap<RAttrId, AttrEntry>,
    // Record only postprocs which prevent item from having twins
    item_specific_postproc_count: usize,
}
impl ItemAttrData {
    #[inline]
    pub(in crate::svc::calc) fn get(&self, attr_rid: RAttrId) -> Option<&AttrEntry> {
        let index = attr_rid.index();
        match index < DENSE_ATTR_COUNT {
            true => match self.dense_positions[index] {
                NO_ENTRY => None,
                position => Some(&self.dense_entries[position as usize].1),
            },
            false => self.sparse.get(&attr_rid),
        }
    }
    fn get_mut(&mut self, attr_rid: RAttrId) -> Option<&mut AttrEntry> {
        let index = attr_rid.index();
        match index < DENSE_ATTR_COUNT {
            true => match self.dense_positions[index] {
                NO_ENTRY => None,
                position => Some(&mut self.dense_entries[position as usize].1),
            },
            false => self.sparse.get_mut(&attr_rid),
        }
    }
    fn get_or_insert(&mut self, attr_rid: RAttrId) -> &mut AttrEntry {
        let index = attr_rid.index();
        match index < DENSE_ATTR_COUNT {
            true => {
                let position = match self.dense_positions[index] {
                    NO_ENTRY => {
                        let position = self.dense_entries.len();
                        self.dense_entries.push((attr_rid, AttrEntry::default()));
                        self.dense_positions[index] = position as u8;
                        position
                    }
                    position => position as usize,
                };
                &mut self.dense_entries[position].1
            }
            false => self.sparse.entry(attr_rid).or_default(),
        }
    }
    pub(in crate::svc::calc) fn iter(&self) -> impl Iterator<Item = (RAttrId, &AttrEntry)> {
        self.dense_entries
            .iter()
            .map(|(attr_rid, attr_entry)| (*attr_rid, attr_entry))
            .chain(self.sparse.iter().map(|(attr_rid, attr_entry)| (*attr_rid, attr_entry)))
    }
    pub(in crate::svc::calc) fn len(&self) -> usize {
        self.dense_entries.len() + self.sparse.len()
    }
    pub(in crate::svc::calc) fn get_postproc(&self, attr_rid: RAttrId) -> Option<ItemAttrPostproc> {
        self.get(attr_rid)?.postproc
    }
    pub(in crate::svc::calc) fn set_value_and_get_postproc(
        &mut self,
        attr_rid: RAttrId,
        value: CalcAttrVals,
    ) -> Option<ItemAttrPostproc> {
        let attr_entry = self.get_or_insert(attr_rid);
        attr_entry.value = Some(value);
        attr_entry.postproc
    }
    pub(in crate::svc::calc) fn unset_value(&mut self, attr_rid: RAttrId) -> bool {
        self.get_mut(attr_rid)
            .is_some_and(|attr_entry| attr_entry.value.take().is_some())
    }
    pub(super) fn copy_from(&mut self, other: &Self) {
        self.dense_positions = other.dense_positions;
        self.dense_entries.clone_from(&other.dense_entries);
        match other.sparse.is_empty() {
            true => self.sparse.clear(),
            false => self.sparse.clone_from(&other.sparse),
        }
        self.item_specific_postproc_count = other.item_specific_postproc_count;
    }
    pub(super) fn add_missing_values(&mut self, other: &Self) {
        for (attr_rid, other_attr_entry) in other.iter() {
            if other_attr_entry.value.is_some() {
                let attr_entry = self.get_or_insert(attr_rid);
                if attr_entry.value.is_none() {
                    attr_entry.value = other_attr_entry.value;
                }
            }
        }
    }
    pub(in crate::svc::calc) fn has_value(&self, attr_rid: RAttrId) -> bool {
        self.get(attr_rid).is_some_and(|attr_entry| attr_entry.value.is_some())
    }
    pub(super) fn has_item_specific_postprocs(&self) -> bool {
        self.item_specific_postproc_count > 0
    }
    pub(in crate::svc::calc) fn reg_postproc(&mut self, attr_rid: RAttrId, postproc: ItemAttrPostproc) {
        let old_postproc = self.get_or_insert(attr_rid).postproc.replace(postproc);
        if old_postproc.is_some_and(|v| v.is_item_specific()) {
            self.item_specific_postproc_count -= 1;
        }
        if postproc.is_item_specific() {
            self.item_specific_postproc_count += 1;
        }
    }
    pub(in crate::svc::calc) fn unreg_postproc(&mut self, attr_rid: RAttrId) -> bool {
        let old_postproc = self.get_mut(attr_rid).and_then(|attr_entry| attr_entry.postproc.take());
        if old_postproc.is_some_and(|v| v.is_item_specific()) {
            self.item_specific_postproc_count -= 1;
        }
        old_postproc.is_some()
    }
    pub(super) fn clear(&mut self) {
        self.dense_positions = [NO_ENTRY; DENSE_ATTR_COUNT];
        self.dense_entries.clear();
        self.item_specific_postproc_count = 0;
        // Clearing a map takes time proportional to its capacity, so don't reuse large ones
        match self.sparse.capacity() <= 128 {
            true => self.sparse.clear(),
            false => self.sparse = RMap::new(),
        }
    }
}
impl Default for ItemAttrData {
    fn default() -> Self {
        Self {
            dense_positions: [NO_ENTRY; DENSE_ATTR_COUNT],
            dense_entries: Vec::new(),
            sparse: RMap::new(),
            item_specific_postproc_count: 0,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::dbg::DebugResult;

    impl ItemAttrData {
        pub(in crate::svc::calc::misc::attr_val_data) fn consistency_check(&self) -> DebugResult {
            let Self {
                dense_positions,
                dense_entries,
                sparse,
                item_specific_postproc_count,
            } = self;
            let postprocs = self.iter().filter_map(|(_, attr_entry)| attr_entry.postproc);
            if postprocs.filter(|v| v.is_item_specific()).count() != *item_specific_postproc_count {
                return Err(Default::default());
            }
            // Each dense entry has to be referenced by the position of its attribute
            let mut referenced = 0;
            for (index, &position) in dense_positions.iter().enumerate() {
                if position == NO_ENTRY {
                    continue;
                }
                match dense_entries.get(position as usize) {
                    Some((attr_rid, _)) if attr_rid.index() == index => referenced += 1,
                    _ => return Err(Default::default()),
                }
            }
            if referenced != dense_entries.len() {
                return Err(Default::default());
            }
            // Densely stored attributes are never stored in the map
            if sparse.keys().any(|attr_rid| attr_rid.index() < DENSE_ATTR_COUNT) {
                return Err(Default::default());
            }
            Ok(())
        }
    }
}
