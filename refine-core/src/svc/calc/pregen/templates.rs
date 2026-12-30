use std::sync::Arc;

use smallvec::SmallVec;

use super::skill_strs::{SkillStrTables, SkillStrTablesMut};
use crate::{
    DetectedItemKind, EffectMode, SkillLevel, Value,
    ad::AItemId,
    rd::{
        RAttr, RAttrConsts, RAttrId, RBuff, RBuffId, REffect, REffectConsts, REffectId, REffectModStrength, RItem,
        RItemEffectOptions, RItemEffectsResolver, RSkill, RSkillEffect, RSkillId, RSkillSelfMod, RState, RcItem,
    },
    svc::calc::{
        AffecteeFilter, Location, LocationKind, ModifierKind, NormalModTemplateId, RawItemModTemplate, RawItemModifier,
        RawModBinding, RawModId, RawModItemDependentError, RawModifier, RawSkillModTemplate, SkillAttrCalc,
        SkillModTable, SkillModTemplateId,
        skill::{SkillModStrength, SkillStrId},
    },
    ud::{UFitId, UItemId},
    util::{DenseId, PDense, RMap},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Interface - general
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Modifiers which do not depend on the item running their effect.
///
/// Built once per runtime data. They are not stored per item: template and affector item in the
/// modifier ID are enough to get the modifier.
///
/// Skills have templates of their own: their strengths are looked up by level of the skill, and
/// what they get to become modifiers is the fit of the skill.
pub(crate) struct RawModTemplates {
    normal: Box<[RawItemModTemplate]>,
    skill: Box<[RawSkillModTemplate]>,
    skill_strs: SkillStrTables,
    skill_mods: SkillModTable,
}
impl RawModTemplates {
    pub(in crate::svc::calc) fn get_normal(
        &self,
        template_id: NormalModTemplateId,
        item_uid: UItemId,
    ) -> RawItemModifier {
        self.normal[template_id.index()].complete_with_affector_uid(item_uid)
    }
    pub(in crate::svc::calc) fn get_skill(&self, template_id: SkillModTemplateId, fit_uid: UFitId) -> RawModifier {
        self.skill[template_id.index()].complete_with_fit_uid(fit_uid)
    }
    pub(in crate::svc::calc) fn iter_normal_effect(
        &self,
        effect: &REffect,
        item_uid: UItemId,
    ) -> impl ExactSizeIterator<Item = (RawModId, RawItemModifier)> {
        let start = effect.rmod_templates.start as usize;
        let end = effect.rmod_templates.end as usize;
        self.normal[start..end].iter().enumerate().map(move |(i, template)| {
            (
                RawModId::from_template(NormalModTemplateId::new(start + i), item_uid),
                template.complete_with_affector_uid(item_uid),
            )
        })
    }
    pub(in crate::svc::calc) fn iter_skill_effect(
        &self,
        skill_effect: &RSkillEffect,
        fit_uid: UFitId,
    ) -> impl ExactSizeIterator<Item = (SkillModTemplateId, RawModifier)> {
        let start = skill_effect.rmod_templates.start as usize;
        let end = skill_effect.rmod_templates.end as usize;
        self.skill[start..end].iter().enumerate().map(move |(i, template)| {
            (
                SkillModTemplateId::new(start + i),
                template.complete_with_fit_uid(fit_uid),
            )
        })
    }
    pub(in crate::svc::calc) fn get_skill_template(&self, template_id: SkillModTemplateId) -> &RawSkillModTemplate {
        &self.skill[template_id.index()]
    }
    pub(in crate::svc::calc) fn get_skill_mods(&self) -> &SkillModTable {
        &self.skill_mods
    }
    pub(in crate::svc::calc) fn get_skill_strength(&self, str_id: SkillStrId, level: SkillLevel) -> Value {
        self.skill_strs.get(str_id, level)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Interface - related to local-modifier-affector optimization
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RawModTemplates {
    pub(crate) fn iter_local_affector_attr_rids(&self) -> impl Iterator<Item = RAttrId> {
        self.normal
            .iter()
            .filter(|template| matches!(template.body.kind, ModifierKind::Local))
            .filter_map(|template| template.get_affector_attr_rid())
    }
    pub(crate) fn iter_effect_local_affector_attr_rids(&self, effect: &REffect) -> impl Iterator<Item = RAttrId> {
        let start = effect.rmod_templates.start as usize;
        let end = effect.rmod_templates.end as usize;
        self.normal[start..end]
            .iter()
            .filter(|template| matches!(template.body.kind, ModifierKind::Local))
            .filter_map(|template| template.get_affector_attr_rid())
    }
    pub(in crate::svc::calc) fn iter_effect_local_by_affector_attr(
        &self,
        effect: &REffect,
        item_uid: UItemId,
        affector_attr_rid: RAttrId,
    ) -> impl Iterator<Item = RawItemModifier> {
        let start = effect.rmod_templates.start as usize;
        let end = effect.rmod_templates.end as usize;
        self.normal[start..end]
            .iter()
            .filter(move |template| {
                matches!(template.body.kind, ModifierKind::Local)
                    && template.get_affector_attr_rid() == Some(affector_attr_rid)
            })
            .map(move |template| template.complete_with_affector_uid(item_uid))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction - general
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RawModTemplates {
    /// Fill templates, removing modifiers from their source, since they won't be needed there
    /// anymore. Skill-specific data is made along the way too.
    pub(crate) fn make(
        items: &mut RMap<AItemId, RcItem>,
        attrs: &PDense<RAttrId, RAttr>,
        effects: &mut PDense<REffectId, REffect>,
        buffs: &PDense<RBuffId, RBuff>,
        attr_consts: &RAttrConsts,
        effect_consts: &REffectConsts,
    ) -> Self {
        // Skill templates - collect their data before effects give up modifiers which become effect
        // templates
        let (skills, skill_strs, skill_templates) =
            collect_skill_data(items, attrs, effects, attr_consts, effect_consts);
        let mut templates = Vec::new();
        for effect in effects.values_mut() {
            let start = templates.len();
            fill_effect_templates(&mut templates, effect, attr_consts);
            fill_buff_templates(&mut templates, effect, buffs);
            effect.rmod_templates = start as u32..templates.len() as u32;
            // Mark effects which still have some modifiers left for generation
            effect.needs_rmod_gen = !effect.modifiers.is_empty()
                || effect.calc_custom_mod.is_some()
                || effect
                    .buff
                    .as_ref()
                    .is_some_and(|buff| buff.attr_merge.is_some() || !buff.full.is_empty());
        }
        let skill_mods = SkillModTable::new(&skills, &skill_templates);
        fill_skill_data(items, skills);
        Self {
            normal: templates.into(),
            skill: skill_templates.into(),
            skill_strs,
            skill_mods,
        }
    }
}

// Modifiers which depend on the item running the effect stay on the effect
fn fill_effect_templates(templates: &mut Vec<RawItemModTemplate>, effect: &mut REffect, attr_consts: &RAttrConsts) {
    let mut effect_mods = std::mem::take(&mut effect.modifiers).into_vec();
    effect_mods.retain(|effect_mod| {
        match RawItemModTemplate::try_from_effect_mod(RawModBinding::NormalTemplate, effect, effect_mod) {
            Ok(Some(template)) => {
                templates.push(template);
                false
            }
            Ok(None) => false,
            Err(RawModItemDependentError) => true,
        }
    });
    effect.modifiers = effect_mods.into_boxed_slice();
    if let Some(custom_mod) = effect.calc_custom_mod {
        match custom_mod.make_rmod(attr_consts, effect) {
            Ok(Some(template)) => {
                templates.push(template);
                effect.calc_custom_mod = None;
            }
            Ok(None) => effect.calc_custom_mod = None,
            Err(RawModItemDependentError) => (),
        }
    }
}

// Buff definitions with a modifier which depends on the item running the effect stay on the effect
fn fill_buff_templates(templates: &mut Vec<RawItemModTemplate>, effect: &mut REffect, buffs: &PDense<RBuffId, RBuff>) {
    let Some(effect_buff) = &mut effect.buff else {
        return;
    };
    let mut buff_fulls = std::mem::take(&mut effect_buff.full).into_vec();
    buff_fulls.retain(|buff_full| {
        // Buff modifiers usually fail all together (e.g. on item-specific resistance check), so do
        // not handle them one-by-one, stick to per-buff granularity
        let start = templates.len();
        let buff = buffs.get(buff_full.buff_rid).unwrap();
        for buff_mod in buff.mods.iter() {
            match RawItemModTemplate::try_from_buff_full_mod(
                RawModBinding::NormalTemplate,
                effect,
                buff,
                buff_full,
                buff_mod,
            ) {
                Ok(Some(template)) => templates.push(template),
                Ok(None) => (),
                Err(RawModItemDependentError) => {
                    templates.truncate(start);
                    return true;
                }
            }
        }
        false
    });
    effect.buff.as_mut().unwrap().full = buff_fulls.into();
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction - skill-related
////////////////////////////////////////////////////////////////////////////////////////////////////
fn collect_skill_data(
    items: &RMap<AItemId, RcItem>,
    attrs: &PDense<RAttrId, RAttr>,
    effects: &PDense<REffectId, REffect>,
    attr_consts: &RAttrConsts,
    effect_consts: &REffectConsts,
) -> (Vec<(AItemId, RSkill)>, SkillStrTables, Vec<RawSkillModTemplate>) {
    let mut skills = Vec::new();
    let mut skill_strs = SkillStrTablesMut::new();
    let mut skill_templates = Vec::new();
    for r_item in items.values() {
        if r_item.base.detected_kind != Some(DetectedItemKind::Skill) {
            continue;
        }
        fill_skill(
            &mut skills,
            &mut skill_strs,
            &mut skill_templates,
            r_item,
            attrs,
            effects,
            attr_consts,
            effect_consts,
        )
    }
    (skills, skill_strs.into_stored(), skill_templates)
}

fn fill_skill(
    skills: &mut Vec<(AItemId, RSkill)>,
    skill_strs: &mut SkillStrTablesMut,
    templates: &mut Vec<RawSkillModTemplate>,
    item: &RItem,
    attrs: &PDense<RAttrId, RAttr>,
    effects: &PDense<REffectId, REffect>,
    attr_consts: &RAttrConsts,
    effect_consts: &REffectConsts,
) {
    // State of an enabled skill
    let skill_state = RState::Offline;
    let online_runs =
        RItemEffectsResolver::resolve_online_effect_status(&item.base, EffectMode::FullCompliance, skill_state);
    let binding = RawModBinding::SkillTemplate(item.base.aid);
    let skill_rid = RSkillId::new(skills.len());
    let templates_start = templates.len();
    // Constructed as modifiers of an item's effect, they become templates once their strengths
    // are known
    let mut constructed = Vec::new();
    let mut template_strs = Vec::new();
    let mut skill_effects = Vec::new();
    let mut self_mods = Vec::new();
    for &effect_rid in item.base.effect_rids.iter() {
        let effect = effects.get(effect_rid).unwrap();
        let self_start = self_mods.len() as u32;
        let template_start = (templates_start + constructed.len()) as u32;
        for effect_mod in effect.modifiers.iter() {
            // Accept only templatable local modifiers
            let Ok(Some(rmod)) = RawItemModTemplate::try_from_effect_mod(binding, effect, effect_mod) else {
                continue;
            };
            if !matches!(rmod.body.kind, ModifierKind::Local) {
                continue;
            }
            match rmod.body.affectee_filter {
                // Self-modifiers
                AffecteeFilter::Direct(Location::Item) => self_mods.push(RSkillSelfMod {
                    strength: effect_mod.strength,
                    op: effect_mod.op,
                    affectee_attr_rid: effect_mod.affectee_attr_rid,
                }),
                // Outgoing modifiers
                AffecteeFilter::Direct(loc)
                | AffecteeFilter::Loc(loc)
                | AffecteeFilter::LocGrp(loc, _)
                | AffecteeFilter::LocSrq(loc, _)
                    if LocationKind::try_from(loc).is_err() => {}
                _ => {
                    constructed.push(rmod);
                    template_strs.push((effect_rid, effect_mod.strength));
                }
            }
        }
        let self_range = self_start..self_mods.len() as u32;
        let template_range = template_start..(templates_start + constructed.len()) as u32;
        // Skip effects without eligible modifiers
        if self_range.is_empty() && template_range.is_empty() {
            continue;
        }
        let runs_by_default = match Some(effect_rid) == effect_consts.online {
            true => online_runs,
            false => RItemEffectsResolver::resolve_effect_status(
                &item.base,
                effect,
                EffectMode::FullCompliance,
                skill_state,
                RItemEffectOptions::NONE,
                online_runs,
            ),
        };
        // Record effect
        skill_effects.push(RSkillEffect {
            effect_rid,
            runs_by_default,
            self_mods: self_range,
            rmod_templates: template_range,
        });
    }
    // Templates which have the same strength (= hardcoded value / source attr ID) will share level
    // values
    let mut known_strs: SmallVec<(REffectModStrength, SkillStrId), 4> = SmallVec::new();
    for (rmod, (effect_rid, strength)) in std::iter::zip(constructed, template_strs) {
        let str_id = match known_strs
            .iter()
            .find(|(known_strength, _)| *known_strength == strength)
        {
            Some((_, str_id)) => *str_id,
            None => {
                let mut level_strs = [Value::ZERO; SkillLevel::COUNT];
                for level in SkillLevel::iter_all() {
                    let attr_calc = SkillAttrCalc {
                        item,
                        skill_effects: &skill_effects,
                        skill_self_mods: &self_mods,
                        skill_level: level,
                        is_effect_running: |skill_effect: &RSkillEffect| skill_effect.runs_by_default,
                        attrs,
                        attr_consts,
                    };
                    level_strs[level.into_u8() as usize] = attr_calc.get_strength(strength);
                }
                let str_id = skill_strs.add(level_strs);
                known_strs.push((strength, str_id));
                str_id
            }
        };
        templates.push(rmod.into_skill_template(SkillModStrength {
            str_id,
            type_aid: item.base.aid,
            skill_rid,
            effect_rid,
            attr_rid: match strength {
                REffectModStrength::Attr(attr_rid) => Some(attr_rid),
                REffectModStrength::Hardcoded(..) => None,
            },
        }));
    }
    let skill = RSkill {
        rid: skill_rid,
        effects: skill_effects.into_boxed_slice(),
        self_mods: self_mods.into_boxed_slice(),
    };
    skills.push((item.base.aid, skill));
}

fn fill_skill_data(items: &mut RMap<AItemId, RcItem>, skills: Vec<(AItemId, RSkill)>) {
    for (skill_aid, skill) in skills.into_iter() {
        Arc::get_mut(items.get_mut(&skill_aid).unwrap()).unwrap().base.skill = Some(Box::new(skill));
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;

    impl RawModTemplates {
        pub(in crate::svc::calc) fn try_get_normal(
            &self,
            template_id: NormalModTemplateId,
            item_uid: UItemId,
        ) -> Option<RawItemModifier> {
            self.normal
                .get(template_id.index())
                .map(|template| template.complete_with_affector_uid(item_uid))
        }
        pub(in crate::svc::calc) fn try_get_skill(
            &self,
            template_id: SkillModTemplateId,
            fit_uid: UFitId,
        ) -> Option<RawModifier> {
            self.skill
                .get(template_id.index())
                .map(|template| template.complete_with_fit_uid(fit_uid))
        }
    }
}
