use crate::{
    svc::{
        SvcCtx,
        calc::{
            AffecteeFilter, CtxItemModifier, Location, LocationKind, RawItemModifier, RawModId,
            registers::{
                RegOp,
                standard::{
                    StandardRegister,
                    affectee_key::{
                        AffecteeKeyDirect, AffecteeKeyLoc, AffecteeKeyLocGrp, AffecteeKeyLocSrq, AffecteeKeyOther,
                        AffecteeKeyOwnSrq, AffecteeKeyRoot,
                    },
                    modifier::func::process_cmod,
                },
            },
        },
    },
    ud::{UFitId, UItem},
};

impl StandardRegister {
    // Keep in sync with query_local_mod: affector attribute changes find local template modifiers
    // through it, not through a register, so both have to build the same context modifier and skip
    // the same raw modifiers
    #[inline(always)]
    pub(in crate::svc::calc) fn process_local_mod<const OP: RegOp>(
        &mut self,
        ctx: &SvcCtx,
        item: &UItem,
        rmod_id: RawModId,
        rmod: RawItemModifier,
    ) -> Option<CtxItemModifier> {
        let fit_uid = item.get_fit_uid();
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(loc) => match loc {
                Location::Item => {
                    let cmod = CtxItemModifier::new(rmod);
                    let key =
                        AffecteeKeyDirect::new(cmod.rmod.affector.espec.item_uid, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.direct, &mut self.cmods.by_aspec);
                    Some(cmod)
                }
                Location::Other => {
                    let cmod = CtxItemModifier::new(rmod);
                    let key =
                        AffecteeKeyOther::new(cmod.rmod.affector.espec.item_uid, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.other, &mut self.cmods.by_aspec);
                    Some(cmod)
                }
                _ => {
                    let fit_uid = fit_uid?;
                    let loc_kind = LocationKind::try_from_local(loc, item, fit_uid, &ctx.u_data.fits).ok()?;
                    let cmod = CtxItemModifier::with_fit(rmod, fit_uid);
                    let key = AffecteeKeyRoot::new(fit_uid, loc_kind, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.root, &mut self.cmods.by_aspec);
                    Some(cmod)
                }
            },
            AffecteeFilter::Loc(loc) => {
                let fit_uid = fit_uid?;
                let loc_kind = LocationKind::try_from_local(loc, item, fit_uid, &ctx.u_data.fits).ok()?;
                let cmod = CtxItemModifier::with_fit(rmod, fit_uid);
                let key = AffecteeKeyLoc::new(fit_uid, loc_kind, cmod.rmod.body.affectee_attr_rid);
                process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.loc, &mut self.cmods.by_aspec);
                Some(cmod)
            }
            AffecteeFilter::LocGrp(loc, item_grp_id) => {
                let fit_uid = fit_uid?;
                let loc_kind = LocationKind::try_from_local(loc, item, fit_uid, &ctx.u_data.fits).ok()?;
                let cmod = CtxItemModifier::with_fit(rmod, fit_uid);
                let key = AffecteeKeyLocGrp::new(fit_uid, loc_kind, item_grp_id, cmod.rmod.body.affectee_attr_rid);
                process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.loc_grp, &mut self.cmods.by_aspec);
                Some(cmod)
            }
            AffecteeFilter::LocSrq(loc, srq_type_aid) => {
                let fit_uid = fit_uid?;
                let loc_kind = LocationKind::try_from_local(loc, item, fit_uid, &ctx.u_data.fits).ok()?;
                let cmod = CtxItemModifier::with_fit(rmod, fit_uid);
                let key = AffecteeKeyLocSrq::new(fit_uid, loc_kind, srq_type_aid, cmod.rmod.body.affectee_attr_rid);
                process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.loc_srq, &mut self.cmods.by_aspec);
                Some(cmod)
            }
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                let fit_uid = fit_uid?;
                let cmod = CtxItemModifier::with_fit(rmod, fit_uid);
                let key = AffecteeKeyOwnSrq::new(fit_uid, srq_type_aid, cmod.rmod.body.affectee_attr_rid);
                process_cmod::<OP, _>(key, rmod_id, &cmod, &mut self.cmods.own_srq, &mut self.cmods.by_aspec);
                Some(cmod)
            }
        }
    }
    // Context modifier the same registration produces, without registering it; has to stay in sync
    // with process_local_mod (same context modifiers, same skipped raw modifiers)
    pub(in crate::svc::calc) fn query_local_mod(
        fit_uid: Option<UFitId>,
        rmod: RawItemModifier,
    ) -> Option<CtxItemModifier> {
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(Location::Item | Location::Other) => Some(CtxItemModifier::new(rmod)),
            AffecteeFilter::Direct(loc)
            | AffecteeFilter::Loc(loc)
            | AffecteeFilter::LocGrp(loc, ..)
            | AffecteeFilter::LocSrq(loc, ..) => {
                let _: LocationKind = loc.try_into().ok()?;
                Some(CtxItemModifier::with_fit(rmod, fit_uid?))
            }
            AffecteeFilter::OwnSrq(..) => Some(CtxItemModifier::with_fit(rmod, fit_uid?)),
        }
    }
}
