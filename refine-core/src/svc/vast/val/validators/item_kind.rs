use itertools::Itertools;

use crate::{
    DetectedItemKind, ItemId, ModuleRack,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UFitId, UItemId, UModule},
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
pub struct ValItemKindIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub item_kinds: Vec<ValItemKindItemInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValItemKindItemInfo {
    /// Item which failed validation
    pub item_id: ItemId,
    /// Detected item kind.
    pub kind: Option<DetectedItemKind>,
    /// Expected item kind for position it was put in.
    pub expected_kind: DetectedItemKind,
}

impl ValIssueItemIterator for ValItemKindIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.item_kinds.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_item_kind_fast(
        &self,
        opts: &ValOptionEnabledInt,
        fit_uid: UFitId,
    ) -> bool {
        (self.item_kind_items.is_empty()
            || self
                .item_kind_items
                .keys()
                .all(|item_uid| opts.kfs_items.contains(item_uid)))
            && (self.item_kind_skills.is_empty()
                || self
                    .item_kind_skills
                    .keys()
                    .all(|&type_aid| opts.is_skill_kf(fit_uid, type_aid)))
    }
    pub(in crate::svc::vast::val) fn validate_item_kind_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        fit_uid: UFitId,
    ) -> ValResult<ValItemKindIssue> {
        let mut item_kinds = self
            .item_kind_items
            .iter()
            .filter_map(|(&item_uid, item_info)| match opts.kfs_items.contains(&item_uid) {
                true => None,
                false => Some(ValItemKindItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    kind: item_info.kind,
                    expected_kind: item_info.expected_kind,
                }),
            })
            .collect_vec();
        // Skills are not items, and are tracked apart from them
        let fit_skills = &ctx.u_data.fits.get(fit_uid).skills;
        item_kinds.extend(self.item_kind_skills.iter().filter_map(|(&type_aid, item_info)| {
            match opts.is_skill_kf(fit_uid, type_aid) {
                true => None,
                false => Some(ValItemKindItemInfo {
                    item_id: fit_skills.get(&type_aid).unwrap().item_id,
                    kind: item_info.kind,
                    expected_kind: item_info.expected_kind,
                }),
            }
        }));
        match item_kinds.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValItemKindIssue { item_kinds }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast) struct ValItemKindItemStored {
    kind: Option<DetectedItemKind>,
    expected_kind: DetectedItemKind,
}
impl ValItemKindItemStored {
    pub(in crate::svc::vast) fn new(kind: Option<DetectedItemKind>, expected_kind: DetectedItemKind) -> Self {
        Self { kind, expected_kind }
    }
}

impl VastFitData {
    pub(in crate::svc::vast) fn item_kind_add(
        &mut self,
        item_uid: UItemId,
        item_kind: Option<DetectedItemKind>,
        expected_kind: DetectedItemKind,
    ) {
        if item_kind != Some(expected_kind) {
            self.item_kind_items
                .insert(item_uid, ValItemKindItemStored::new(item_kind, expected_kind));
        }
    }
    pub(in crate::svc::vast) fn item_kind_remove(
        &mut self,
        item_uid: UItemId,
        item_kind: Option<DetectedItemKind>,
        expected_kind: DetectedItemKind,
    ) {
        if item_kind != Some(expected_kind) {
            self.item_kind_items.remove(&item_uid);
        }
    }
    pub(in crate::svc::vast) fn module_item_kind_add(
        &mut self,
        item_uid: UItemId,
        item_kind: Option<DetectedItemKind>,
        module: &UModule,
    ) {
        self.item_kind_add(item_uid, item_kind, get_module_expected_kind(module));
    }
    pub(in crate::svc::vast) fn module_item_kind_remove(
        &mut self,
        item_uid: UItemId,
        item_kind: Option<DetectedItemKind>,
        module: &UModule,
    ) {
        self.item_kind_remove(item_uid, item_kind, get_module_expected_kind(module));
    }
}

fn get_module_expected_kind(module: &UModule) -> DetectedItemKind {
    match module.get_rack() {
        ModuleRack::High => DetectedItemKind::ModuleHigh,
        ModuleRack::Mid => DetectedItemKind::ModuleMid,
        ModuleRack::Low => DetectedItemKind::ModuleLow,
    }
}
