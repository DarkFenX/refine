use std::collections::hash_map::Entry;

use crate::{
    DetectedItemKind, SkillLevel,
    ad::AItemId,
    svc::vast::{
        Vast, VastFitData,
        val::{ValItemKindItemStored, ValSrqSkillStored, is_skill_level_missing},
    },
    ud::{UData, UFitSkills, USkillKey},
    util::RMap,
};

impl Vast {
    pub(in crate::svc) fn skill_added(&mut self, u_data: &UData, skill_key: USkillKey) {
        self.skill_loaded(u_data, skill_key);
        let fit_skills = &u_data.fits.get(skill_key.fit_uid).skills;
        let new_lvl = fit_skills.get(&skill_key.type_aid).unwrap().level;
        let fit_data = self.get_fit_data_mut(skill_key.fit_uid);
        fit_data.skill_level_changed(u_data, fit_skills, skill_key.type_aid, None, Some(new_lvl));
    }
    pub(in crate::svc) fn skill_loaded(&mut self, u_data: &UData, skill_key: USkillKey) {
        let USkillKey { fit_uid, type_aid } = skill_key;
        let fit_skills = &u_data.fits.get(fit_uid).skills;
        let fit_data = self.get_fit_data_mut(fit_uid);
        match u_data.get_rd().get_item_by_aid(&type_aid) {
            Some(item) => {
                if item.base.detected_kind != Some(DetectedItemKind::Skill) {
                    let item_kind = ValItemKindItemStored::new(item.base.detected_kind, DetectedItemKind::Skill);
                    fit_data.item_kind_skills.insert(type_aid, item_kind);
                    // Runtime data lists dependent skills only for item types detected as skills,
                    // items which were detected differently need special handling
                    if !item.base.srqs.is_empty() {
                        fit_data.srqs_unlisted_skills.insert(type_aid);
                    }
                }
                fit_data.refresh_skill_srqs(u_data, |skill_aid| fit_skills.get(skill_aid).map(|v| v.level), type_aid);
            }
            None => {
                fit_data.not_loaded_skills.insert(type_aid);
            }
        }
    }
    pub(in crate::svc) fn skill_unloaded(&mut self, skill_key: USkillKey) {
        let USkillKey { fit_uid, type_aid } = skill_key;
        let fit_data = self.get_fit_data_mut(fit_uid);
        fit_data.not_loaded_skills.remove(&type_aid);
        fit_data.item_kind_skills.remove(&type_aid);
        fit_data.srqs_unlisted_skills.remove(&type_aid);
        fit_data.srqs_missing_skills.remove(&type_aid);
    }
    pub(in crate::svc) fn skill_removed(&mut self, u_data: &UData, skill_key: USkillKey) {
        self.skill_unloaded(skill_key);
        let fit_skills = &u_data.fits.get(skill_key.fit_uid).skills;
        let old_lvl = fit_skills.get(&skill_key.type_aid).unwrap().level;
        let fit_data = self.get_fit_data_mut(skill_key.fit_uid);
        fit_data.skill_level_changed(u_data, fit_skills, skill_key.type_aid, Some(old_lvl), None);
    }
    pub(in crate::svc) fn skill_level_changed(&mut self, u_data: &UData, skill_key: USkillKey, old_lvl: SkillLevel) {
        let fit_skills = &u_data.fits.get(skill_key.fit_uid).skills;
        let new_lvl = fit_skills.get(&skill_key.type_aid).unwrap().level;
        let fit_data = self.get_fit_data_mut(skill_key.fit_uid);
        fit_data.skill_level_changed(u_data, fit_skills, skill_key.type_aid, Some(old_lvl), Some(new_lvl));
    }
}

impl VastFitData {
    fn skill_level_changed(
        &mut self,
        u_data: &UData,
        fit_skills: &UFitSkills,
        type_aid: AItemId,
        old_lvl: Option<SkillLevel>,
        new_lvl: Option<SkillLevel>,
    ) {
        // The skill is taken as it is after the change, regardless of what its fit holds right now
        let get_lvl = |skill_aid: &AItemId| match *skill_aid == type_aid {
            true => new_lvl,
            false => fit_skills.get(skill_aid).map(|v| v.level),
        };
        // Items which need the skill
        for &item_uid in self.srqs_skill_item_map.get(&type_aid) {
            let required_lvl = *u_data
                .items
                .get(item_uid)
                .get_effective_skill_reqs()
                .unwrap()
                .get(&type_aid)
                .unwrap();
            update_missing_skill(&mut self.srqs_missing_items, item_uid, type_aid, new_lvl, required_lvl);
        }
        // Skills which need the skill; only those for which the change makes a difference
        for &(dependent_aid, required_lvl) in u_data.get_rd().get_skills_requiring_skill(&type_aid) {
            let was_missing = is_skill_level_missing(old_lvl, required_lvl);
            let is_missing = is_skill_level_missing(new_lvl, required_lvl);
            match (was_missing, is_missing) {
                // One missing requirement is enough to fail. Only skills of the fit are tracked
                (false, true) if get_lvl(&dependent_aid).is_some() => {
                    self.srqs_missing_skills.insert(dependent_aid);
                }
                // Other requirements can still be missing
                (true, false) if self.srqs_missing_skills.contains(&dependent_aid) => {
                    self.refresh_skill_srqs(u_data, get_lvl, dependent_aid);
                }
                _ => (),
            }
        }
        if !self.srqs_unlisted_skills.is_empty() {
            let unlisted_type_aids = self.srqs_unlisted_skills.iter().copied().collect::<Vec<_>>();
            for unlisted_tyype_aid in unlisted_type_aids {
                self.refresh_skill_srqs(u_data, get_lvl, unlisted_tyype_aid);
            }
        }
    }
    // Skill requirements of a skill itself. Only the fact of failure is kept, details are composed
    // when they are requested
    fn refresh_skill_srqs<F>(&mut self, u_data: &UData, get_lvl: F, type_aid: AItemId)
    where
        F: Fn(&AItemId) -> Option<SkillLevel>,
    {
        let failed = match u_data.get_rd().get_item_by_aid(&type_aid) {
            Some(item) => item
                .base
                .srqs
                .iter()
                .any(|(srq_aid, &required_lvl)| is_skill_level_missing(get_lvl(srq_aid), required_lvl)),
            None => false,
        };
        match failed {
            true => self.srqs_missing_skills.insert(type_aid),
            false => self.srqs_missing_skills.remove(&type_aid),
        };
    }
}

fn update_missing_skill<K>(
    srqs_missing: &mut RMap<K, RMap<AItemId, ValSrqSkillStored>>,
    key: K,
    skill_aid: AItemId,
    current_lvl: Option<SkillLevel>,
    required_lvl: SkillLevel,
) where
    K: Eq + std::hash::Hash,
{
    match is_skill_level_missing(current_lvl, required_lvl) {
        true => {
            let missing_skill = ValSrqSkillStored {
                current_lvl,
                required_lvl,
            };
            srqs_missing.entry(key).or_default().insert(skill_aid, missing_skill);
        }
        false => {
            // Keep root container clean if there are no missing skills left
            if let Entry::Occupied(mut missing_skills_entry) = srqs_missing.entry(key) {
                missing_skills_entry.get_mut().remove(&skill_aid);
                if missing_skills_entry.get().is_empty() {
                    missing_skills_entry.remove();
                }
            }
        }
    }
}
