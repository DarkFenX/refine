use crate::{
    Value,
    ad::AItemId,
    rd::{RAttrId, REffectModStrength},
    svc::{
        SvcCtx,
        calc::{Calc, SkillStrId, SkillView},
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
    // Skill attribute the strength is taken from, none for hardcoded strengths
    pub(in crate::svc::calc) attr_rid: Option<RAttrId>,
}

impl SkillModStrength {
    pub(in crate::svc::calc) fn get_strength(&self, calc: &mut Calc, ctx: &SvcCtx, fit_uid: UFitId) -> Option<Value> {
        let fit_skill = ctx.u_data.fits.get(fit_uid).skills.get(&self.type_aid)?;
        calc.skill_reads.mark(fit_uid, self.str_id);
        match fit_skill.is_plain() {
            true => Some(ctx.rmt().get_skill_strength(self.str_id, fit_skill.level)),
            // Tables assume that the skill runs effects it runs by default
            false => self.get_strength_calculated(ctx, fit_uid),
        }
    }
    #[cold]
    fn get_strength_calculated(&self, ctx: &SvcCtx, fit_uid: UFitId) -> Option<Value> {
        let skill_view = SkillView::try_make(ctx.u_data, USkillKey::new(fit_uid, self.type_aid))?;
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
