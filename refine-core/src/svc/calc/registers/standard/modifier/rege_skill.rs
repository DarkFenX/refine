use crate::{
    svc::calc::{
        AffecteeFilter, CtxModKey, RawModifier, SkillModTemplateId,
        registers::{
            RegOp,
            standard::{StandardRegister, modifier::func::process_skill_ckey},
        },
    },
    ud::UFitId,
};

impl StandardRegister {
    /// Skills are not items, and apply only modifiers which affect items of their fit.
    ///
    /// Only effects which do not run by default have to be registered, the rest is in the skill
    /// modifier table.
    pub(in crate::svc::calc) fn process_skill_mod<const OP: RegOp>(
        &mut self,
        fit_uid: UFitId,
        template_id: SkillModTemplateId,
        rmod: RawModifier,
    ) {
        let ckey = CtxModKey::Skill(template_id, fit_uid);
        let attr_rid = rmod.body.affectee_attr_rid;
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(loc) if let Ok(loc_kind) = loc.try_into() => {
                process_skill_ckey::<OP, _>((fit_uid, loc_kind, attr_rid), ckey, &mut self.cmods.root);
            }
            AffecteeFilter::Loc(loc) if let Ok(loc_kind) = loc.try_into() => {
                process_skill_ckey::<OP, _>((fit_uid, loc_kind, attr_rid), ckey, &mut self.cmods.loc);
            }
            AffecteeFilter::LocGrp(loc, item_grp_id) if let Ok(loc_kind) = loc.try_into() => {
                let key = (fit_uid, loc_kind, item_grp_id, attr_rid);
                process_skill_ckey::<OP, _>(key, ckey, &mut self.cmods.loc_grp);
            }
            AffecteeFilter::LocSrq(loc, srq_type_aid) if let Ok(loc_kind) = loc.try_into() => {
                let key = (fit_uid, loc_kind, srq_type_aid, attr_rid);
                process_skill_ckey::<OP, _>(key, ckey, &mut self.cmods.loc_srq);
            }
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                process_skill_ckey::<OP, _>((fit_uid, srq_type_aid, attr_rid), ckey, &mut self.cmods.own_srq);
            }
            _ => (),
        }
    }
}
