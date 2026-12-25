use itertools::Itertools;

use crate::{
    Count, ItemId, ItemTypeId,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    util::RMap,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde::Serialize),
    serde(transparent)
)]
#[derive(Clone)]
pub struct ValMaxTypeIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub item_types: Vec<ValMaxTypeTypeInfo>,
}

#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde_tuple::Serialize_tuple)
)]
#[derive(Clone)]
pub struct ValMaxTypeTypeInfo {
    /// Type ID of an item this fit has too many.
    pub item_type_id: ItemTypeId,
    /// Items of this type which are fit. All of them count towards the limit, including items which
    /// have no limit themselves.
    pub item_type_item_ids: Vec<ItemId>,
    /// Items which break the limit, and what the limit is.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValMaxTypeItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValMaxTypeItemInfo {
    /// Item which failed validation.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// Max count of items of the same type ID this item allows to have.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub limit: Count,
}

impl ValIssueItemIterator for ValMaxTypeIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.item_types
            .iter()
            .flat_map(|item_type| item_type.items.iter().map(|item| item.item_id))
            .collect_vec()
            .into_iter()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_max_type_fitted_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        for item_type_data in self.mods_svcs_max_type_fitted.values() {
            let fitted = Count::from_usize_clamped(item_type_data.len());
            for (&item_uid, &allowed) in item_type_data.iter() {
                if let Some(allowed) = allowed
                    && fitted > allowed
                    && !opts.kfs_items.contains(&item_uid)
                {
                    return false;
                }
            }
        }
        true
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_max_type_fitted_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValMaxTypeIssue> {
        let mut item_types = RMap::new();
        for (&item_aid, item_type_data) in self.mods_svcs_max_type_fitted.iter() {
            let fitted = Count::from_usize_clamped(item_type_data.len());
            for (&item_uid, &allowed) in item_type_data.iter() {
                if let Some(allowed) = allowed
                    && fitted > allowed
                    && !opts.kfs_items.contains(&item_uid)
                {
                    item_types
                        .entry(item_aid)
                        .or_insert_with(|| ValMaxTypeTypeInfo {
                            item_type_id: ItemTypeId::from_aid(item_aid),
                            item_type_item_ids: item_type_data
                                .keys()
                                .map(|&type_item_uid| ctx.u_data.items.get_id_by_uid(type_item_uid))
                                .collect(),
                            items: Vec::new(),
                        })
                        .items
                        .push(ValMaxTypeItemInfo {
                            item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                            limit: allowed,
                        });
                }
            }
        }
        match item_types.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValMaxTypeIssue {
                item_types: item_types.into_values().collect(),
            }),
        }
    }
}
