use crate::{
    Value,
    ad::AItemId,
    rd::{RAttrId, REffectId, REffectModStrength, RSkillId},
    svc::{
        SvcCtx,
        calc::{Calc, SkillStatus, SkillStrId, SkillView},
    },
    ud::{UFitId, USkillKey},
};

/// Strength of a modifier which comes from a skill.
///
/// Attributes of skills are not calculated, the strength is looked up by level of the skill.
#[cfg_attr(feature = "dev", derive(PartialEq))]
#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct SkillModStrength {
    pub(in crate::svc::calc) str_id: SkillStrId,
    pub(in crate::svc::calc) type_aid: AItemId,
    pub(in crate::svc::calc) skill_rid: RSkillId,
    pub(in crate::svc::calc) effect_rid: REffectId,
    // Skill attribute the strength is taken from, none for hardcoded strengths
    pub(in crate::svc::calc) attr_rid: Option<RAttrId>,
    // Whether the effect runs on an enabled skill which has no effect mode overrides
    pub(in crate::svc::calc) runs_by_default: bool,
}

impl SkillModStrength {
    #[inline(always)]
    pub(in crate::svc::calc) fn get_strength(&self, calc: &mut Calc, ctx: &SvcCtx, fit_uid: UFitId) -> Option<Value> {
        match calc.skills.use_status(fit_uid, self.skill_rid) {
            SkillStatus::Plain(level) if self.runs_by_default => Some(ctx.rmt().get_skill_strength(self.str_id, level)),
            SkillStatus::Special => self.get_strength_calculated(ctx, fit_uid),
            SkillStatus::Plain(..) | SkillStatus::Absent => None,
        }
    }
    #[cold]
    #[inline(never)]
    fn get_strength_calculated(&self, ctx: &SvcCtx, fit_uid: UFitId) -> Option<Value> {
        let skill_view = SkillView::try_make(ctx.u_data, USkillKey::new(fit_uid, self.type_aid))?;
        if !skill_view.is_effect_running(ctx.u_data.get_rd().get_effect_by_rid(self.effect_rid)) {
            return None;
        }
        match self.attr_rid {
            Some(attr_rid) => Some(
                skill_view
                    .make_attr_calc()
                    .get_strength(REffectModStrength::Attr(attr_rid)),
            ),
            // Hardcoded strengths do not depend on anything
            None => Some(ctx.rmt().get_skill_strength(self.str_id, skill_view.fit_skill.level)),
        }
    }
}
