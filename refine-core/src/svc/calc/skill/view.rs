use crate::{
    ad::AItemId,
    rd::{
        RData, REffect, RItem, RItemEffectOptions, RItemEffectsResolver, RSkill, RSkillEffect, RSkillSelfMod, RState,
    },
    svc::calc::SkillAttrCalc,
    ud::{UData, UFitSkill, UFitSkills, USkillKey},
};

/// A skill whose item type is available, with everything needed to work with it.
///
/// Skills are not items, and what a usual item carries has to be gathered from several places.
#[derive(Copy, Clone)]
pub(crate) struct SkillView<'a> {
    pub(crate) r_data: &'a RData,
    pub(crate) fit_skills: &'a UFitSkills,
    pub(crate) fit_skill: &'a UFitSkill,
    pub(crate) type_aid: AItemId,
    pub(crate) item: &'a RItem,
}
impl<'a> SkillView<'a> {
    pub(crate) fn try_make(u_data: &'a UData, skill_key: USkillKey) -> Option<Self> {
        let fit_skills = &u_data.fits.get(skill_key.fit_uid).skills;
        Some(Self {
            r_data: u_data.get_rd(),
            fit_skills,
            fit_skill: fit_skills.get(&skill_key.type_aid)?,
            type_aid: skill_key.type_aid,
            item: u_data.get_rd().get_item_by_aid(&skill_key.type_aid)?,
        })
    }
    pub(crate) fn get_skill(&self) -> Option<&'a RSkill> {
        self.item.base.skill.as_deref()
    }
    pub(crate) fn is_effect_running(&self, effect: &REffect) -> bool {
        // A skill has two states, like an item which can be only offline or disabled
        let state = match self.fit_skill.enabled {
            true => RState::Offline,
            false => RState::Disabled,
        };
        let online_effect_rid = self.r_data.get_effect_consts().online;
        let online_mode = match online_effect_rid {
            Some(online_effect_rid) => self
                .fit_skills
                .get_effect_mode_by_rid(&self.type_aid, online_effect_rid),
            None => Default::default(),
        };
        let online_runs = RItemEffectsResolver::resolve_online_effect_status(&self.item.base, online_mode, state);
        if Some(effect.rid) == online_effect_rid {
            return online_runs;
        }
        RItemEffectsResolver::resolve_effect_status(
            &self.item.base,
            effect,
            self.fit_skills.get_effect_mode_by_rid(&self.type_aid, effect.rid),
            state,
            RItemEffectOptions::NONE,
            online_runs,
        )
    }
    pub(crate) fn is_skill_effect_running(&self, skill_effect: &RSkillEffect) -> bool {
        match self.fit_skill.is_plain() {
            true => skill_effect.runs_by_default,
            false => self.is_effect_running(self.r_data.get_effect_by_rid(skill_effect.effect_rid)),
        }
    }
    pub(crate) fn make_attr_calc(&self) -> SkillAttrCalc<'a, impl Fn(&RSkillEffect) -> bool + use<'a>> {
        let view = *self;
        let (effects, self_mods): (&[RSkillEffect], &[RSkillSelfMod]) = match self.get_skill() {
            Some(skill) => (&skill.effects, &skill.self_mods),
            None => (&[], &[]),
        };
        SkillAttrCalc {
            item: self.item,
            skill_effects: effects,
            skill_self_mods: self_mods,
            skill_level: self.fit_skill.level,
            is_effect_running: move |skill_effect: &RSkillEffect| view.is_skill_effect_running(skill_effect),
            attrs: self.r_data.get_attrs(),
            attr_consts: self.r_data.get_attr_consts(),
        }
    }
}
