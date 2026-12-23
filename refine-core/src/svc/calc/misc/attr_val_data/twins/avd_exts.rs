use std::collections::hash_map::Entry;

use smallvec::SmallVec;

use super::{
    filter::TwinFilterPosition,
    key::TwinKey,
    set::{TwinSet, TwinSetPosition},
};
use crate::{
    svc::calc::misc::attr_val_data::{AttrValData, id::AttrDataId},
    ud::{UData, UItem, UItemId},
};

impl AttrValData {
    // Query methods
    /// Items which share values with the passed one, including the item itself.
    ///
    /// Can be empty if the item has no twins.
    pub(in crate::svc::calc) fn get_twin_uids(&self, item_uid: UItemId) -> &[UItemId] {
        match self.data_ids.try_get(item_uid) {
            Some(&data_id) if let Some(twin_set) = self.twin_sets.get(data_id) => &twin_set.item_uids,
            _ => &[],
        }
    }
    /// Tells if it makes sense to look for twins of the item.
    #[inline(always)]
    pub(in crate::svc::calc) fn can_find_twins(&self, item_uid: UItemId) -> bool {
        let twin_info = *self.twin_infos.get(item_uid);
        twin_info.set_position == TwinSetPosition::NONE
            && self.twin_filter.has_same_type_items(twin_info.filter_position)
    }
    /// Returns ID which is the same for all twins of passed one.
    #[inline(always)]
    pub(in crate::svc::calc) fn get_twin_data_id(&self, item_uid: UItemId) -> Option<AttrDataId> {
        match self.twin_infos.get(item_uid).set_position {
            TwinSetPosition::NONE => None,
            _ => self.data_ids.try_get(item_uid).copied(),
        }
    }
    // Modification methods
    #[inline(always)]
    pub(in crate::svc::calc::misc::attr_val_data) fn twins_item_loaded(&mut self, item_uid: UItemId, item: &UItem) {
        let filter_position = self.twin_filter.add(item);
        self.twin_infos.get_mut(item_uid).filter_position = filter_position;
    }
    /// Returns true if other items still use the data.
    #[inline(always)]
    pub(in crate::svc::calc::misc::attr_val_data) fn twins_item_unloaded(
        &mut self,
        item_uid: UItemId,
        data_id: AttrDataId,
    ) -> bool {
        let twin_info = self.twin_infos.take(item_uid);
        self.twin_filter.remove(twin_info.filter_position);
        twin_info.set_position != TwinSetPosition::NONE && self.remove_from_twin_set(data_id, twin_info.set_position)
    }
    /// Has to be called before a change of what the item modifies.
    #[inline(always)]
    pub(in crate::svc::calc) fn separate_from_twins_with_other(&mut self, item_uid: UItemId, item: &UItem) {
        // If an item never has twins, neither does its charge or container
        if self.twin_infos.get(item_uid).filter_position == TwinFilterPosition::NONE {
            return;
        }
        self.separate_from_twins(item_uid);
        if let Some(other_uid) = item.get_other_uid() {
            self.separate_from_twins(other_uid);
        }
    }
    /// Has to be called before a change which can make values of the item different from its
    /// twins'.
    #[inline(always)]
    pub(in crate::svc::calc) fn separate_from_twins(&mut self, item_uid: UItemId) {
        let set_position = self.twin_infos.get(item_uid).set_position;
        if set_position != TwinSetPosition::NONE {
            self.separate_from_twin_set(item_uid, set_position);
        }
    }
    /// Finds twins of the item, and starts sharing values with them. Returns true if there are any.
    pub(in crate::svc::calc) fn find_twins(&mut self, u_data: &UData, item_uid: UItemId) -> bool {
        // Projected effects target a specific item
        if u_data.items.get(item_uid).iter_in_projs().is_some_and(|v| v.len() > 0) {
            return false;
        }
        let Some(key) = TwinKey::try_make(u_data, item_uid) else {
            return false;
        };
        let item_data_id = self.data_ids.get_mut(item_uid);
        if self.datas.get(*item_data_id).unwrap().has_item_specific_postprocs() {
            return false;
        }
        let twin_info = self.twin_infos.get_mut(item_uid);
        match self.twin_data_ids.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(*item_data_id);
                let twin_set = TwinSet {
                    key,
                    item_uids: SmallVec::from_slice(&[item_uid]),
                };
                self.twin_sets.insert(*item_data_id, twin_set);
                twin_info.set_position = TwinSetPosition::from_usize(0);
                false
            }
            Entry::Occupied(entry) => {
                let twin_data_id = *entry.get();
                let old_data_id = std::mem::replace(item_data_id, twin_data_id);
                // Values which only this item has could be used to calculate something else, which
                // has to be cleared when they change
                let (old_data, twin_data) = self.datas.get_two_mut(old_data_id, twin_data_id).unwrap();
                twin_data.add_missing_values(old_data);
                let twin_set = self.twin_sets.get_mut(twin_data_id).unwrap();
                twin_info.set_position = TwinSetPosition::from_usize(twin_set.item_uids.len());
                twin_set.item_uids.push(item_uid);
                self.release_data(old_data_id);
                true
            }
        }
    }
    // Private methods
    #[inline(never)]
    fn separate_from_twin_set(&mut self, item_uid: UItemId, set_position: TwinSetPosition) {
        let twin_data_id = *self.data_ids.get(item_uid);
        if self.remove_from_twin_set(twin_data_id, set_position) {
            // Something else could be calculated using the values, so the item keeps them
            let item_data_id = self.datas.acquire();
            let (item_data, twin_data) = self.datas.get_two_mut(item_data_id, twin_data_id).unwrap();
            item_data.copy_from(twin_data);
            *self.data_ids.get_mut(item_uid) = item_data_id;
        }
        self.twin_infos.get_mut(item_uid).set_position = TwinSetPosition::NONE;
    }
    // Returns true if other items still use the data
    fn remove_from_twin_set(&mut self, data_id: AttrDataId, set_position: TwinSetPosition) -> bool {
        let twin_set = self.twin_sets.get_mut(data_id).unwrap();
        twin_set.item_uids.swap_remove(set_position.into_usize());
        if let Some(&moved_uid) = twin_set.item_uids.get(set_position.into_usize()) {
            self.twin_infos.get_mut(moved_uid).set_position = set_position;
        }
        if !twin_set.item_uids.is_empty() {
            return true;
        }
        self.twin_data_ids.remove(&twin_set.key);
        self.twin_sets.remove(data_id);
        false
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, util::RSet};

    impl AttrValData {
        /// Items which share values, for each container they share.
        pub(in crate::svc::calc) fn iter_twin_uids(&self) -> impl Iterator<Item = &[UItemId]> {
            self.twin_sets.iter().map(|(_, twin_set)| twin_set.item_uids.as_slice())
        }
        pub(in crate::svc::calc::misc::attr_val_data) fn twins_consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                data_ids,
                datas,
                twin_data_ids,
                twin_sets,
                twin_infos,
                twin_filter,
            } = self;
            twin_filter.consistency_check(
                data_ids
                    .iter()
                    .filter(|(_, data_id)| **data_id != AttrDataId::NONE)
                    .map(|(item_uid, _)| (u_data.items.get(item_uid), twin_infos.get(item_uid).filter_position)),
            )?;
            let mut unshared_data_ids = RSet::new();
            for (item_uid, &data_id) in data_ids.iter() {
                if data_id == AttrDataId::NONE {
                    continue;
                }
                // Data is either listed for all the items which use it, or used by just one item
                match twin_infos.get(item_uid).set_position {
                    set_position if set_position != TwinSetPosition::NONE => {
                        if twin_sets
                            .get(data_id)
                            .and_then(|v| v.item_uids.get(set_position.into_usize()))
                            != Some(&item_uid)
                        {
                            return Err(Default::default());
                        }
                    }
                    _ => {
                        if twin_sets.get(data_id).is_some() || !unshared_data_ids.insert(data_id) {
                            return Err(Default::default());
                        }
                    }
                }
            }
            for (data_id, twin_set) in twin_sets.iter() {
                if twin_data_ids.get(&twin_set.key) != Some(&data_id) {
                    return Err(Default::default());
                }
                for &item_uid in twin_set.item_uids.iter() {
                    if *data_ids.get(item_uid) != data_id {
                        return Err(Default::default());
                    }
                }
                twin_set.consistency_check(u_data)?;
                if datas.get(data_id).is_none_or(|v| v.has_item_specific_postprocs()) {
                    return Err(Default::default());
                }
            }
            if twin_data_ids.len() != twin_sets.iter().count() {
                return Err(Default::default());
            }
            Ok(())
        }
    }
}
