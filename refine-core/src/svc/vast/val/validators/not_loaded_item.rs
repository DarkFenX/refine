use itertools::Itertools;

use crate::{
    ItemId,
    svc::{
        SvcCtx, Vast,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UFitId, UItemId},
    util::RSet,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct ValNotLoadedItemIssue {
    /// Items which couldn't be loaded from current sol data source.
    pub item_ids: Vec<ItemId>,
}

impl ValIssueItemIterator for ValNotLoadedItemIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.item_ids.iter().copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Vast {
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        validate_fast(&opts.kfs_items, &self.not_loaded)
    }
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValNotLoadedItemIssue> {
        validate_verbose(&opts.kfs_items, &self.not_loaded, ctx)
    }
}

impl VastFitData {
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_fast(
        &self,
        opts: &ValOptionEnabledInt,
        fit_uid: UFitId,
    ) -> bool {
        validate_fast(&opts.kfs_items, &self.not_loaded_items)
            && (self.not_loaded_skills.is_empty()
                || self
                    .not_loaded_skills
                    .iter()
                    .all(|&type_aid| opts.is_skill_kf(fit_uid, type_aid)))
    }
    pub(in crate::svc::vast::val) fn validate_not_loaded_item_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        fit_uid: UFitId,
    ) -> ValResult<ValNotLoadedItemIssue> {
        let mut item_ids = collect_item_ids(&opts.kfs_items, &self.not_loaded_items, ctx);
        let fit_skills = &ctx.u_data.fits.get(fit_uid).skills;
        item_ids.extend(self.not_loaded_skills.iter().filter_map(
            |&type_aid| match opts.is_skill_kf(fit_uid, type_aid) {
                true => None,
                false => Some(fit_skills.get(&type_aid).unwrap().item_id),
            },
        ));
        match item_ids.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValNotLoadedItemIssue { item_ids }),
        }
    }
}

fn validate_fast(kfs: &RSet<UItemId>, not_loaded: &RSet<UItemId>) -> bool {
    match kfs.is_empty() {
        true => not_loaded.is_empty(),
        false => not_loaded.difference(kfs).next().is_none(),
    }
}

fn collect_item_ids(kfs: &RSet<UItemId>, not_loaded: &RSet<UItemId>, ctx: &SvcCtx) -> Vec<ItemId> {
    not_loaded
        .iter()
        .filter_map(|&item_uid| match kfs.contains(&item_uid) {
            true => None,
            false => Some(ctx.u_data.items.get_id_by_uid(item_uid)),
        })
        .collect_vec()
}

fn validate_verbose(kfs: &RSet<UItemId>, not_loaded: &RSet<UItemId>, ctx: &SvcCtx) -> ValResult<ValNotLoadedItemIssue> {
    let item_ids = collect_item_ids(kfs, not_loaded, ctx);
    match item_ids.is_empty() {
        true => ValResult::Passed,
        false => ValResult::Failed(ValNotLoadedItemIssue { item_ids }),
    }
}
