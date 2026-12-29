use crate::{
    svc::{
        SvcCtx,
        calc::{
            AffecteeFilter, CtxModifier, Location, LocationKind, ModifierKind, RawModifier,
            registers::standard::data::StandardRegister,
        },
    },
    ud::{UFitId, UItem, UItemId, UShipKind},
};

impl StandardRegister {
    // Query methods
    pub(in crate::svc::calc) fn fill_affectees(
        &self,
        reuse_affectees: &mut Vec<UItemId>,
        ctx: &SvcCtx,
        cmod: &CtxModifier,
    ) {
        // All the context modifiers passed to this method have to come from the standard register.
        // This way we can ensure context modifiers are valid, and make processing cheaper
        reuse_affectees.clear();
        match (cmod.ctx.get_fit_uid(), cmod.ctx.get_item_uid()) {
            (None, None) => self.fill_no_context(reuse_affectees, ctx, &cmod.rmod),
            (None, Some(item_uid)) => match cmod.rmod.body.kind {
                ModifierKind::Buff | ModifierKind::FleetBuff | ModifierKind::Targeted => {
                    self.fill_direct_only(reuse_affectees, &cmod.rmod, item_uid)
                }
                _ => (),
            },
            (Some(fit_uid), None) => self.fill_for_fit(reuse_affectees, ctx, &cmod.rmod, fit_uid),
            (Some(fit_uid), Some(item_uid)) => match cmod.rmod.body.kind {
                ModifierKind::Targeted => {
                    self.fill_for_fit_item_target(reuse_affectees, ctx, &cmod.rmod, fit_uid, item_uid)
                }
                ModifierKind::Buff | ModifierKind::FleetBuff => {
                    self.fill_for_fit_item_buff(reuse_affectees, ctx, &cmod.rmod, fit_uid)
                }
                _ => (),
            },
        }
    }
    // Private methods
    fn fill_no_context(&self, affectees: &mut Vec<UItemId>, ctx: &SvcCtx, rmod: &RawModifier) {
        // No-context modifiers are used only for self/other modifications of items
        if let AffecteeFilter::Direct(loc) = rmod.body.affectee_filter
            && let Some(espec) = rmod.get_item_espec()
        {
            match loc {
                Location::Item => {
                    affectees.push(espec.item_uid);
                }
                Location::Other => {
                    let item = ctx.u_data.items.get(espec.item_uid);
                    if let Some(other_item_uid) = item.get_other_uid() {
                        affectees.push(other_item_uid);
                    }
                }
                _ => (),
            }
        }
    }
    fn fill_for_fit(&self, affectees: &mut Vec<UItemId>, ctx: &SvcCtx, rmod: &RawModifier, fit_uid: UFitId) {
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(loc) if let Some(loc_kind) = get_active_loc_kind(ctx, rmod, loc, fit_uid) => {
                let key = (fit_uid, loc_kind);
                self.affectee_root.extend_vec(affectees, &key);
            }
            AffecteeFilter::Loc(loc) if let Some(loc_kind) = get_active_loc_kind(ctx, rmod, loc, fit_uid) => {
                let key = (fit_uid, loc_kind);
                self.affectee_loc.extend_vec(affectees, &key);
            }
            AffecteeFilter::LocGrp(loc, item_grp_id)
                if let Some(loc_kind) = get_active_loc_kind(ctx, rmod, loc, fit_uid) =>
            {
                let key = (fit_uid, loc_kind, item_grp_id);
                self.affectee_loc_grp.extend_vec(affectees, &key);
            }
            AffecteeFilter::LocSrq(loc, srq_type_aid)
                if let Some(loc_kind) = get_active_loc_kind(ctx, rmod, loc, fit_uid) =>
            {
                let key = (fit_uid, loc_kind, srq_type_aid);
                self.affectee_loc_srq.extend_vec(affectees, &key);
            }
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                let key = (fit_uid, srq_type_aid);
                self.affectee_own_srq.extend_vec(affectees, &key);
            }
            _ => (),
        }
    }
    fn fill_for_fit_item_target(
        &self,
        affectees: &mut Vec<UItemId>,
        ctx: &SvcCtx,
        rmod: &RawModifier,
        fit_uid: UFitId,
        projectee_uid: UItemId,
    ) {
        match rmod.body.affectee_filter {
            AffecteeFilter::Loc(..) => {
                let projectee_item = ctx.u_data.items.get(projectee_uid);
                if let UItem::Ship(projectee_ship) = projectee_item
                    && let Ok(loc_kind) = projectee_ship.get_ship_kind().try_into()
                {
                    let key = (projectee_ship.get_fit_uid(), loc_kind);
                    self.affectee_loc.extend_vec(affectees, &key);
                }
            }
            AffecteeFilter::LocGrp(_, item_grp_id) => {
                let projectee_item = ctx.u_data.items.get(projectee_uid);
                if let UItem::Ship(projectee_ship) = projectee_item
                    && let Ok(loc_kind) = projectee_ship.get_ship_kind().try_into()
                {
                    let key = (projectee_ship.get_fit_uid(), loc_kind, item_grp_id);
                    self.affectee_loc_grp.extend_vec(affectees, &key);
                }
            }
            AffecteeFilter::LocSrq(_, srq_type_aid) => {
                let projectee_item = ctx.u_data.items.get(projectee_uid);
                if let UItem::Ship(projectee_ship) = projectee_item
                    && let Ok(loc_kind) = projectee_ship.get_ship_kind().try_into()
                {
                    let key = (projectee_ship.get_fit_uid(), loc_kind, srq_type_aid);
                    self.affectee_loc_srq.extend_vec(affectees, &key);
                }
            }
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                let key = (fit_uid, srq_type_aid);
                self.affectee_own_srq.extend_vec(affectees, &key);
            }
            _ => (),
        }
    }
    fn fill_for_fit_item_buff(&self, affectees: &mut Vec<UItemId>, ctx: &SvcCtx, rmod: &RawModifier, fit_uid: UFitId) {
        match rmod.body.affectee_filter {
            AffecteeFilter::Loc(..) => {
                let fit = ctx.u_data.fits.get(fit_uid);
                if let Ok(loc_kind) = fit.ship_kind.try_into() {
                    let key = (fit_uid, loc_kind);
                    self.affectee_loc.extend_vec(affectees, &key);
                }
            }
            AffecteeFilter::LocGrp(_, item_grp_id) => {
                let fit = ctx.u_data.fits.get(fit_uid);
                if let Ok(loc_kind) = fit.ship_kind.try_into() {
                    let key = (fit_uid, loc_kind, item_grp_id);
                    self.affectee_loc_grp.extend_vec(affectees, &key);
                }
            }
            AffecteeFilter::LocSrq(_, srq_type_aid) => {
                let fit = ctx.u_data.fits.get(fit_uid);
                if let Ok(loc_kind) = fit.ship_kind.try_into() {
                    let key = (fit_uid, loc_kind, srq_type_aid);
                    self.affectee_loc_srq.extend_vec(affectees, &key);
                }
            }
            _ => (),
        }
    }
    fn fill_direct_only(&self, affectees: &mut Vec<UItemId>, rmod: &RawModifier, projectee_uid: UItemId) {
        if let AffecteeFilter::Direct(..) = rmod.body.affectee_filter {
            affectees.push(projectee_uid);
        }
    }
}

/// Location kind the fit has at the moment, none if there is nothing for the modifier to affect.
#[inline(always)]
fn get_active_loc_kind(ctx: &SvcCtx, rmod: &RawModifier, loc: Location, fit_uid: UFitId) -> Option<LocationKind> {
    match loc {
        Location::Char => Some(LocationKind::Character),
        Location::Ship => match ctx.u_data.fits.get(fit_uid).ship_kind {
            UShipKind::Ship => Some(LocationKind::Ship),
            UShipKind::Structure if can_modify_struct_via_ship_loc(ctx, rmod) => Some(LocationKind::Structure),
            _ => None,
        },
        Location::Structure => match ctx.u_data.fits.get(fit_uid).ship_kind {
            UShipKind::Structure => Some(LocationKind::Structure),
            _ => None,
        },
        _ => None,
    }
}

// Out of line, since it is needed just for structures
#[cold]
#[inline(never)]
fn can_modify_struct_via_ship_loc(ctx: &SvcCtx, rmod: &RawModifier) -> bool {
    match rmod.get_item_espec() {
        Some(espec) => ctx.u_data.items.get(espec.item_uid).can_modify_struct_via_ship_loc(),
        None => false,
    }
}
