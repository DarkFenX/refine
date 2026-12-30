use crate::{
    rd::{RAttrId, RSkillEffect},
    svc::{
        SvcCtx,
        calc::{Calc, CtxModKey, CtxModifier, SkillStatus, SkillView, registers::RegOp},
    },
    ud::{UFitId, UItem, USkillKey},
};

// Skills are not items: all a skill does is applying modifiers to items of its fit. What those
// modifiers are is known in advance, and is taken from the data source. Only effects which do not
// run by default have to register their modifiers.
impl Calc {
    // Query methods
    pub(in crate::svc::calc) fn get_skill_mods_for_affectee(
        &self,
        reuse_ckeys: &mut Vec<CtxModKey>,
        ctx: &SvcCtx,
        item: &UItem,
        attr_rid: RAttrId,
    ) {
        if let Some(fit_uid) = item.get_fit_uid() {
            let fit = ctx.u_data.fits.get(fit_uid);
            reuse_ckeys.extend(
                ctx.rmt()
                    .get_skill_mods()
                    .iter_for_affectee(item, fit, attr_rid)
                    .filter_map(|template_id| {
                        let skill_rid = ctx.rmt().get_skill_template(template_id).affector.skill_rid;
                        match self.skills.get_status(fit_uid, skill_rid) {
                            SkillStatus::Absent => None,
                            _ => Some(CtxModKey::Skill(template_id, fit_uid)),
                        }
                    }),
            );
        }
    }
    // Modification methods
    pub(in crate::svc) fn skill_registered(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        self.process_skill::<{ RegOp::Reg }>(ctx, skill_key);
    }
    pub(in crate::svc) fn skill_unregistered(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        self.process_skill::<{ RegOp::Unreg }>(ctx, skill_key);
    }
    pub(in crate::svc) fn skill_level_changed(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        let Some(skill_view) = SkillView::try_make(ctx.u_data, skill_key) else {
            return;
        };
        let Some(skill) = skill_view.get_skill() else {
            return;
        };
        let status = SkillStatus::from_fit_skill(skill_view.fit_skill);
        if !self.skills.set_status(skill_key.fit_uid, skill.rid, status) {
            return;
        }
        for skill_effect in skill.effects.iter() {
            if skill_effect.runs_by_default || skill_view.is_skill_effect_running(skill_effect) {
                self.clear_skill_effect_affectees(ctx, skill_key.fit_uid, skill_effect);
            }
        }
    }
    // Private methods
    fn process_skill<const OP: RegOp>(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        let Some(skill_view) = SkillView::try_make(ctx.u_data, skill_key) else {
            return;
        };
        let Some(skill) = skill_view.get_skill() else {
            return;
        };
        let status = match OP {
            RegOp::Reg => SkillStatus::from_fit_skill(skill_view.fit_skill),
            RegOp::Unreg => SkillStatus::Absent,
        };
        let was_used = self.skills.set_status(skill_key.fit_uid, skill.rid, status);
        for skill_effect in skill.effects.iter() {
            match skill_effect.runs_by_default {
                // Cleared even if the effect is not running: the skill is not considered as used
                // anymore, and nothing would clear it when the effect starts
                true if was_used => self.clear_skill_effect_affectees(ctx, skill_key.fit_uid, skill_effect),
                true => (),
                false if skill_view.is_skill_effect_running(skill_effect) => {
                    for (template_id, rmod) in ctx.rmt().iter_skill_effect(skill_effect, skill_key.fit_uid) {
                        self.std.process_skill_mod::<OP>(skill_key.fit_uid, template_id, rmod);
                    }
                    self.clear_skill_effect_affectees(ctx, skill_key.fit_uid, skill_effect);
                }
                false => (),
            }
        }
    }
    fn clear_skill_effect_affectees(&mut self, ctx: &SvcCtx, fit_uid: UFitId, skill_effect: &RSkillEffect) {
        let mut reuse_items = self.reuse.items.take();
        for (_, rmod) in ctx.rmt().iter_skill_effect(skill_effect, fit_uid) {
            self.force_mod_affectee_attr_recalc(&mut reuse_items, ctx, &CtxModifier::with_fit(rmod, fit_uid));
        }
        self.reuse.items.put(reuse_items);
    }
}
