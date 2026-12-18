use crate::{
    svc::{
        SvcCtx,
        calc::{Calc, SkillView, registers::RegOp},
    },
    ud::USkillKey,
};

// Skills are not items: all a skill does is applying modifiers to items of its fit, and those are
// registered and unregistered here, without anything else items go through.
impl Calc {
    pub(in crate::svc) fn skill_registered(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        self.process_skill::<{ RegOp::Reg }>(ctx, skill_key);
    }
    pub(in crate::svc) fn skill_unregistered(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        self.process_skill::<{ RegOp::Unreg }>(ctx, skill_key);
    }
    pub(in crate::svc) fn skill_level_changed(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        // Strengths of skill modifiers are looked up by level, and nothing has to be registered
        // anew; only what the skill affects has to be cleared
        let Some(skill_view) = SkillView::try_make(ctx.u_data, skill_key) else {
            return;
        };
        let Some(skill) = skill_view.get_skill() else {
            return;
        };
        // Nothing depends on the level until something is calculated with the skill
        if !self.skill_reads.take(skill_key.fit_uid, skill) {
            return;
        }
        let mut reuse_items = self.reuse.items.take();
        for skill_effect in skill.effects.iter() {
            if skill_effect.rmod_templates.is_empty() || !skill_view.is_skill_effect_running(skill_effect) {
                continue;
            }
            for (_, rmod) in ctx.rmt().iter_skill_effect(skill_effect, skill_key.fit_uid) {
                if let Some(cmod) = self.std.query_skill_mod(skill_key.fit_uid, rmod) {
                    self.force_mod_affectee_attr_recalc(&mut reuse_items, ctx, &cmod);
                }
            }
        }
        self.reuse.items.put(reuse_items);
    }
    fn process_skill<const OP: RegOp>(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        let Some(skill_view) = SkillView::try_make(ctx.u_data, skill_key) else {
            return;
        };
        let Some(skill) = skill_view.get_skill() else {
            return;
        };
        // Everything the skill affects is cleared below
        self.skill_reads.take(skill_key.fit_uid, skill);
        let mut reuse_items = self.reuse.items.take();
        for skill_effect in skill.effects.iter() {
            if skill_effect.rmod_templates.is_empty() || !skill_view.is_skill_effect_running(skill_effect) {
                continue;
            }
            for (template_id, rmod) in ctx.rmt().iter_skill_effect(skill_effect, skill_key.fit_uid) {
                if let Some(cmod) = self.std.process_skill_mod::<OP>(skill_key.fit_uid, template_id, rmod) {
                    self.force_mod_affectee_attr_recalc(&mut reuse_items, ctx, &cmod);
                }
            }
        }
        self.reuse.items.put(reuse_items);
    }
}
