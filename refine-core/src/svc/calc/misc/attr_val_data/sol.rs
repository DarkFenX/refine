use super::{
    id::AttrDataId,
    item::ItemAttrData,
    twins::{ItemTwinInfo, TwinFilter, TwinKey, TwinSet},
};
use crate::{
    svc::calc::ItemAttrPostproc,
    ud::{UData, UItem, UItemId},
    util::{PDensePool, RMap, SDense, SDenseDefault},
};

/// Calculated attribute values of all loaded items.
///
/// Items which are guaranteed to have the same attribute values are twins, and share one container
/// with values. Items look for their twins when their values are requested, and are separated from
/// twins before a change which can make values of an item different.
#[derive(Clone)]
pub(in crate::svc::calc) struct AttrValData {
    // Data which holds values of an item, indexed by item UID
    pub(super) data_ids: SDenseDefault<UItemId, AttrDataId>,
    pub(super) datas: PDensePool<AttrDataId, ItemAttrData>,
    // Data and items which use it, for items which looked for their twins, even if none were found
    pub(super) twin_data_ids: RMap<TwinKey, AttrDataId>,
    pub(super) twin_sets: SDense<AttrDataId, TwinSet>,
    // Indexed by item UID
    pub(super) twin_infos: SDenseDefault<UItemId, ItemTwinInfo>,
    pub(super) twin_filter: TwinFilter,
}
impl AttrValData {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            data_ids: SDenseDefault::new(AttrDataId::NONE),
            datas: PDensePool::new(),
            twin_data_ids: RMap::new(),
            twin_sets: SDense::new(),
            twin_infos: SDenseDefault::new(ItemTwinInfo::NONE),
            twin_filter: TwinFilter::new(),
        }
    }
    // Query methods
    #[inline(always)]
    pub(in crate::svc::calc) fn get_item_attr_data(&self, item_uid: UItemId) -> Option<&ItemAttrData> {
        self.datas.get(*self.data_ids.try_get(item_uid)?)
    }
    #[inline(always)]
    pub(in crate::svc::calc) fn get_item_attr_data_mut(&mut self, item_uid: UItemId) -> Option<&mut ItemAttrData> {
        self.datas.get_mut(*self.data_ids.try_get(item_uid)?)
    }
    // Modification methods
    pub(in crate::svc::calc) fn item_loaded(&mut self, u_data: &UData, item_uid: UItemId, item: &UItem) {
        let data_id = self.datas.acquire();
        *self.data_ids.get_mut(item_uid) = data_id;
        match item {
            UItem::Fighter(..) if let Some(count_attr_rid) = u_data.get_rd().get_attr_consts().ftr_sq_size => {
                let item_data = self.datas.get_mut(data_id).unwrap();
                item_data.reg_postproc(count_attr_rid, ItemAttrPostproc::FighterCount);
            }
            UItem::Ship(..) if let Some(ss_attr_rid) = u_data.get_rd().get_attr_consts().pilot_security_status => {
                let item_data = self.datas.get_mut(data_id).unwrap();
                item_data.reg_postproc(ss_attr_rid, ItemAttrPostproc::SecStatus);
            }
            _ => (),
        }
        self.twins_item_loaded(item_uid, item);
    }
    pub(in crate::svc::calc) fn item_unloaded(&mut self, item_uid: UItemId) {
        let data_id = self.data_ids.take(item_uid);
        if self.twins_item_unloaded(item_uid, data_id) {
            return;
        }
        self.release_data(data_id);
    }
    pub(super) fn release_data(&mut self, data_id: AttrDataId) {
        self.datas.get_mut(data_id).unwrap().clear();
        self.datas.release(data_id);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::dbg::DebugResult;

    impl AttrValData {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                data_ids,
                datas,
                // Checked with twins
                twin_data_ids: _,
                twin_sets: _,
                twin_infos: _,
                twin_filter: _,
            } = self;
            for (item_uid, &data_id) in data_ids.iter() {
                if data_id == AttrDataId::NONE {
                    continue;
                }
                item_uid.consistency_check(u_data, true)?;
                let Some(item_data) = datas.get(data_id) else {
                    return Err(Default::default());
                };
                item_data.consistency_check()?;
                for (attr_rid, attr_entry) in item_data.iter() {
                    attr_rid.consistency_check(u_data)?;
                    if let Some(attr_val) = attr_entry.value {
                        attr_val.base.into_value().consistency_check()?;
                        attr_val.modified_l1.consistency_check()?;
                        attr_val.modified_l2.consistency_check()?;
                    }
                }
            }
            self.twins_consistency_check(u_data)?;
            Ok(())
        }
    }
}
