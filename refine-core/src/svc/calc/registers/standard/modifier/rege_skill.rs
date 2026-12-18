use crate::{
    svc::calc::{
        AffecteeFilter, CtxModKey, CtxModifier, LocationKind, RawModifier, SkillModTemplateId,
        registers::{
            RegOp,
            standard::{StandardRegister, modifier::func::process_skill_ckey},
        },
    },
    ud::UFitId,
};

impl StandardRegister {
    // Skills are not items, and apply only modifiers which affect items of their fit
    pub(in crate::svc::calc) fn process_skill_mod<const OP: RegOp>(
        &mut self,
        fit_uid: UFitId,
        template_id: SkillModTemplateId,
        rmod: RawModifier,
    ) -> Option<CtxModifier> {
        let ckey = CtxModKey::Skill(template_id, fit_uid);
        let attr_rid = rmod.body.affectee_attr_rid;
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(loc) => {
                let loc_kind: LocationKind = loc.try_into().ok()?;
                process_skill_ckey::<OP, _>((fit_uid, loc_kind, attr_rid), ckey, &mut self.cmods.root);
            }
            AffecteeFilter::Loc(loc) => {
                let loc_kind: LocationKind = loc.try_into().ok()?;
                process_skill_ckey::<OP, _>((fit_uid, loc_kind, attr_rid), ckey, &mut self.cmods.loc);
            }
            AffecteeFilter::LocGrp(loc, item_grp_id) => {
                let loc_kind: LocationKind = loc.try_into().ok()?;
                let key = (fit_uid, loc_kind, item_grp_id, attr_rid);
                process_skill_ckey::<OP, _>(key, ckey, &mut self.cmods.loc_grp);
            }
            AffecteeFilter::LocSrq(loc, srq_type_aid) => {
                let loc_kind: LocationKind = loc.try_into().ok()?;
                let key = (fit_uid, loc_kind, srq_type_aid, attr_rid);
                process_skill_ckey::<OP, _>(key, ckey, &mut self.cmods.loc_srq);
            }
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                process_skill_ckey::<OP, _>((fit_uid, srq_type_aid, attr_rid), ckey, &mut self.cmods.own_srq);
            }
        }
        Some(CtxModifier::with_fit(rmod, fit_uid))
    }
    // Context modifier the same registration produces, without registering it; has to stay in sync
    // with process_skill_mod (same skipped raw modifiers)
    pub(in crate::svc::calc) fn query_skill_mod(&self, fit_uid: UFitId, rmod: RawModifier) -> Option<CtxModifier> {
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(loc)
            | AffecteeFilter::Loc(loc)
            | AffecteeFilter::LocGrp(loc, ..)
            | AffecteeFilter::LocSrq(loc, ..) => {
                let _: LocationKind = loc.try_into().ok()?;
            }
            AffecteeFilter::OwnSrq(..) => (),
        }
        Some(CtxModifier::with_fit(rmod, fit_uid))
    }
}
