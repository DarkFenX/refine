use crate::{
    rd::RAttrId,
    svc::{
        SvcCtx,
        calc::{Calc, CtxModKey, CtxModifier, SkillStatus},
    },
    ud::{UItem, USkillKey},
};

// Skills are not items: all a skill does is applying modifiers to items of its fit. What those
// modifiers are is known in advance, and is taken from the data source.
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
    /// Has to be called after any change of a skill, addition included.
    pub(in crate::svc) fn skill_changed(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        let fit_skill = ctx.u_data.get_fit_skill(skill_key);
        self.set_skill_status(ctx, skill_key, SkillStatus::from_fit_skill(&fit_skill));
    }
    pub(in crate::svc) fn skill_removed(&mut self, ctx: &SvcCtx, skill_key: USkillKey) {
        self.set_skill_status(ctx, skill_key, SkillStatus::Absent);
    }
    // Private methods
    fn set_skill_status(&mut self, ctx: &SvcCtx, skill_key: USkillKey, status: SkillStatus) {
        let USkillKey { fit_uid, type_aid } = skill_key;
        let Some(skill) =
            (ctx.u_data.get_rd().get_item_by_aid(&type_aid)).and_then(|r_item| r_item.base.skill.as_ref())
        else {
            return;
        };
        if !self.skills.set_status(fit_uid, skill.rid, status) {
            return;
        }
        // Cleared even if effects are not running: the skill is not considered as used anymore, and
        // nothing would clear it when they start
        let mut reuse_items = self.reuse.items.take();
        for rmod in ctx.rmt().iter_skill(skill, fit_uid) {
            self.force_mod_affectee_attr_recalc(&mut reuse_items, ctx, &CtxModifier::with_fit(rmod, fit_uid));
        }
        self.reuse.items.put(reuse_items);
    }
}
