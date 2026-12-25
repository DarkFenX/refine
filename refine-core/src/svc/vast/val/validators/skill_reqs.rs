use itertools::Itertools;

use crate::{
    ItemId, ItemTypeId, SkillLevel,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UFitId,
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
pub struct ValSrqIssue {
    /// Items and their unsatisfied skill requirements, which are defined as another list of skills
    /// and info about levels.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub items: Vec<ValSrqItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Clone)]
pub struct ValSrqItemInfo {
    /// Item with unsatisfied skill requirements
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// List of missing skills.
    #[cfg_attr(feature = "serde", vec_map(value, serialize_as = "serde_with::KeyValueMap<_>"))]
    pub missing_skills: Vec<ValSrqSkillInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValSrqSkillInfo {
    pub skill_type_id: ItemTypeId,
    /// Current skill level, None if skill is absent on the fit.
    pub current_lvl: Option<SkillLevel>,
    /// Skill level required by the item.
    pub required_lvl: SkillLevel,
}

impl ValIssueItemIterator for ValSrqIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.items.iter().map(|item| item.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_skill_reqs_fast(
        &self,
        opts: &ValOptionEnabledInt,
        fit_uid: UFitId,
    ) -> bool {
        (self.srqs_missing_items.is_empty()
            || self
                .srqs_missing_items
                .keys()
                .all(|item_uid| opts.kfs_items.contains(item_uid)))
            && (self.srqs_missing_skills.is_empty()
                || self
                    .srqs_missing_skills
                    .iter()
                    .all(|&type_aid| opts.is_skill_kf(fit_uid, type_aid)))
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_skill_reqs_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        fit_uid: UFitId,
    ) -> ValResult<ValSrqIssue> {
        let mut items = self
            .srqs_missing_items
            .iter()
            .filter_map(|(&item_uid, missing_skills)| match opts.kfs_items.contains(&item_uid) {
                true => None,
                false => Some(ValSrqItemInfo {
                    item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                    missing_skills: missing_skills
                        .iter()
                        .map(|(&skill_item_aid, skill_info)| ValSrqSkillInfo {
                            skill_type_id: ItemTypeId::from_aid(skill_item_aid),
                            current_lvl: skill_info.current_lvl,
                            required_lvl: skill_info.required_lvl,
                        })
                        .collect_vec(),
                }),
            })
            .collect_vec();
        // For skills, only the fact of failure is tracked, and details are composed here
        items.reserve(self.srqs_missing_skills.len());
        let fit_skills = &ctx.u_data.fits.get(fit_uid).skills;
        for &type_aid in self.srqs_missing_skills.iter() {
            if opts.is_skill_kf(fit_uid, type_aid) {
                continue;
            }
            let Some(item) = ctx.u_data.get_rd().get_item_by_aid(&type_aid) else {
                continue;
            };
            let missing_skills = item
                .base
                .srqs
                .iter()
                .filter_map(|(&srq_aid, &required_lvl)| {
                    let current_lvl = fit_skills.get(&srq_aid).map(|v| v.level);
                    match is_skill_level_missing(current_lvl, required_lvl) {
                        true => Some(ValSrqSkillInfo {
                            skill_type_id: ItemTypeId::from_aid(srq_aid),
                            current_lvl,
                            required_lvl,
                        }),
                        false => None,
                    }
                })
                .collect_vec();
            items.push(ValSrqItemInfo {
                item_id: fit_skills.get(&type_aid).unwrap().item_id,
                missing_skills,
            });
        }
        match items.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValSrqIssue { items }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast) struct ValSrqSkillStored {
    pub(in crate::svc::vast) current_lvl: Option<SkillLevel>,
    pub(in crate::svc::vast) required_lvl: SkillLevel,
}

pub(in crate::svc::vast) fn is_skill_level_missing(current_lvl: Option<SkillLevel>, required_lvl: SkillLevel) -> bool {
    match current_lvl {
        Some(current_lvl) => current_lvl < required_lvl,
        None => true,
    }
}
