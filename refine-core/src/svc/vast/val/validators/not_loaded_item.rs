use itertools::Itertools;

use crate::{
    ItemId,
    svc::{SvcCtx, Vast, vast::VastFitData},
    ud::UItemId,
    util::RSet,
    val::{ValFailItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct ValNotLoadedItemFail {
    /// Items which couldn't be loaded from current sol data source.
    pub item_ids: Vec<ItemId>,
}

impl ValFailItemIterator for ValNotLoadedItemFail {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.item_ids.iter().copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Vast {
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_fast(&self, kfs: &RSet<UItemId>) -> bool {
        validate_fast(kfs, &self.not_loaded)
    }
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_verbose(
        &self,
        kfs: &RSet<UItemId>,
        ctx: &SvcCtx,
    ) -> ValResult<ValNotLoadedItemFail> {
        validate_verbose(kfs, &self.not_loaded, ctx)
    }
}

impl VastFitData {
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_fast(&self, kfs: &RSet<UItemId>) -> bool {
        validate_fast(kfs, &self.not_loaded)
    }
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_verbose(
        &self,
        kfs: &RSet<UItemId>,
        ctx: &SvcCtx,
    ) -> ValResult<ValNotLoadedItemFail> {
        validate_verbose(kfs, &self.not_loaded, ctx)
    }
}

fn validate_fast(kfs: &RSet<UItemId>, not_loaded: &RSet<UItemId>) -> bool {
    match kfs.is_empty() {
        true => not_loaded.is_empty(),
        false => not_loaded.difference(kfs).next().is_none(),
    }
}

fn validate_verbose(kfs: &RSet<UItemId>, not_loaded: &RSet<UItemId>, ctx: &SvcCtx) -> ValResult<ValNotLoadedItemFail> {
    let item_ids = not_loaded
        .iter()
        .filter_map(|&item_uid| match kfs.contains(&item_uid) {
            true => None,
            false => Some(ctx.u_data.items.ext_id_by_int_id(item_uid)),
        })
        .collect_vec();
    match item_ids.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValNotLoadedItemFail { item_ids }),
    }
}
