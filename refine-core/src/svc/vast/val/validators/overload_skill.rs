use itertools::Itertools;

use crate::{
    ItemId, SkillLevel,
    ad::AItemId,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UFit,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde_tuple::Serialize_tuple)
)]
#[derive(Clone)]
pub struct ValOverloadSkillIssue {
    /// Current level of the Thermodynamics skill.
    pub td_lvl: Option<SkillLevel>,
    /// Overloaded modules which do not pass the check, and required Thermodynamics skill level.
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub module_reqs: Vec<ValOverloadSkillItemInfo>,
}

#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValOverloadSkillItemInfo {
    /// Overloaded item which fails the validation.
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub item_id: ItemId,
    /// Level of the Thermodynamics skill it needs to be overloadable.
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub level_req: SkillLevel,
}

impl ValIssueItemIterator for ValOverloadSkillIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.module_reqs.iter().map(|module| module.item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_overload_skill_fast(
        &self,
        opts: &ValOptionEnabledInt,
        fit: &UFit,
    ) -> bool {
        if self.overload_td_lvl.is_empty() {
            return true;
        }
        let td_lvl = match fit.skills.get(&AItemId::THERMODYNAMICS) {
            Some(skill) => skill.level,
            None => return self.overload_td_lvl.is_subset(&opts.kfs_items),
        };
        self.overload_td_lvl
            .iter()
            .all(|(item_uid, &req_lvl)| td_lvl >= req_lvl || opts.kfs_items.contains(item_uid))
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_overload_skill_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        fit: &UFit,
    ) -> ValResult<ValOverloadSkillIssue> {
        if self.overload_td_lvl.is_empty() {
            return ValResult::Passed;
        }
        let td_lvl = fit.skills.get(&AItemId::THERMODYNAMICS).map(|v| v.level);
        let module_reqs = self
            .overload_td_lvl
            .iter()
            .filter_map(|(&item_uid, &req_lvl)| {
                match td_lvl.map(|td_lvl| td_lvl >= req_lvl).unwrap_or(false) || opts.kfs_items.contains(&item_uid) {
                    true => None,
                    false => Some(ValOverloadSkillItemInfo {
                        item_id: ctx.u_data.items.get_id_by_uid(item_uid),
                        level_req: req_lvl,
                    }),
                }
            })
            .collect_vec();
        match module_reqs.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValOverloadSkillIssue { td_lvl, module_reqs }),
        }
    }
}
