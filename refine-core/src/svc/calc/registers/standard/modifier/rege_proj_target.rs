use crate::{
    svc::calc::{
        AffecteeFilter, CtxItemModifier, Location, RawItemModifier, RawModId,
        registers::{
            RegOp, process_entry,
            standard::{
                affectee_key::{
                    AffecteeKeyDirect, AffecteeKeyLoc, AffecteeKeyLocGrp, AffecteeKeyLocSrq, AffecteeKeyOwnSrq,
                },
                data::{StandardRegisterCtxMods, StandardRegisterRawProjStatus},
                modifier::func::process_cmod,
            },
        },
    },
    ud::{UItem, UItemId, UShipKind},
};

pub(super) fn process_target_mod_projection<const OP: RegOp>(
    reg_proj_status: &mut StandardRegisterRawProjStatus,
    reg_cmods: &mut StandardRegisterCtxMods,
    rmod_id: RawModId,
    rmod: RawItemModifier,
    projectee_uid: UItemId,
    projectee_item: &UItem,
) -> Option<CtxItemModifier> {
    match rmod.body.affectee_filter {
        AffecteeFilter::Direct(Location::Target) => {
            let cmod = CtxItemModifier::with_item(rmod, projectee_uid);
            let key = AffecteeKeyDirect::new(projectee_uid, cmod.rmod.body.affectee_attr_rid);
            process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.direct, &mut reg_cmods.by_aspec);
            Some(cmod)
        }
        AffecteeFilter::Loc(Location::Target) if let UItem::Ship(projectee_ship) = projectee_item => {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLoc::new(fit_uid, loc_kind, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc, &mut reg_cmods.by_aspec);
                    process_entry::<OP, _, _>(&mut reg_proj_status.active, projectee_uid, rmod_id);
                    Some(cmod)
                }
                _ => {
                    process_entry::<OP, _, _>(&mut reg_proj_status.inactive, projectee_uid, rmod_id);
                    None
                }
            }
        }
        AffecteeFilter::LocGrp(Location::Target, item_grp_id) if let UItem::Ship(projectee_ship) = projectee_item => {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLocGrp::new(fit_uid, loc_kind, item_grp_id, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc_grp, &mut reg_cmods.by_aspec);
                    process_entry::<OP, _, _>(&mut reg_proj_status.active, projectee_uid, rmod_id);
                    Some(cmod)
                }
                _ => {
                    process_entry::<OP, _, _>(&mut reg_proj_status.inactive, projectee_uid, rmod_id);
                    None
                }
            }
        }
        AffecteeFilter::LocSrq(Location::Target, srq_type_aid) if let UItem::Ship(projectee_ship) = projectee_item => {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLocSrq::new(fit_uid, loc_kind, srq_type_aid, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc_srq, &mut reg_cmods.by_aspec);
                    process_entry::<OP, _, _>(&mut reg_proj_status.active, projectee_uid, rmod_id);
                    Some(cmod)
                }
                _ => {
                    process_entry::<OP, _, _>(&mut reg_proj_status.inactive, projectee_uid, rmod_id);
                    None
                }
            }
        }
        AffecteeFilter::OwnSrq(srq_type_aid) if let UItem::Ship(projectee_ship) = projectee_item => {
            let fit_uid = projectee_ship.get_fit_uid();
            let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
            let key = AffecteeKeyOwnSrq::new(fit_uid, srq_type_aid, cmod.rmod.body.affectee_attr_rid);
            process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.own_srq, &mut reg_cmods.by_aspec);
            Some(cmod)
        }
        _ => None,
    }
}
pub(super) fn query_target_mod(
    rmod: RawItemModifier,
    projectee_uid: UItemId,
    projectee_item: &UItem,
) -> Option<CtxItemModifier> {
    {
        match rmod.body.affectee_filter {
            AffecteeFilter::Direct(Location::Target) => {
                let cmod = CtxItemModifier::with_item(rmod, projectee_uid);
                Some(cmod)
            }
            AffecteeFilter::Loc(Location::Target)
            | AffecteeFilter::LocGrp(Location::Target, _)
            | AffecteeFilter::LocSrq(Location::Target, _)
                if let UItem::Ship(projectee_ship) = projectee_item =>
            {
                match projectee_ship.get_ship_kind() {
                    UShipKind::Ship | UShipKind::Structure => {
                        let fit_uid = projectee_ship.get_fit_uid();
                        let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
                        Some(cmod)
                    }
                    _ => None,
                }
            }
            AffecteeFilter::OwnSrq(..) if let UItem::Ship(projectee_ship) = projectee_item => {
                let fit_uid = projectee_ship.get_fit_uid();
                let cmod = CtxItemModifier::with_fit_item(rmod, fit_uid, projectee_uid);
                Some(cmod)
            }
            _ => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Functions which are called when already projectee item is loaded/unloaded. Only modifiers which
// depend on projectee item properties should be processed by those functions.
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) fn process_affectee_for_proj_target<const OP: RegOp>(
    reg_cmods: &mut StandardRegisterCtxMods,
    rmod_id: RawModId,
    rmod: &RawItemModifier,
    projectee_uid: UItemId,
    projectee_item: &UItem,
) -> bool {
    match rmod.body.affectee_filter {
        AffecteeFilter::Loc(loc)
            if let Location::Target = loc
                && let UItem::Ship(projectee_ship) = projectee_item =>
        {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(*rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLoc::new(fit_uid, loc_kind, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc, &mut reg_cmods.by_aspec);
                    true
                }
                _ => false,
            }
        }
        AffecteeFilter::LocGrp(loc, item_grp_id)
            if let Location::Target = loc
                && let UItem::Ship(projectee_ship) = projectee_item =>
        {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(*rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLocGrp::new(fit_uid, loc_kind, item_grp_id, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc_grp, &mut reg_cmods.by_aspec);
                    true
                }
                _ => false,
            }
        }
        AffecteeFilter::LocSrq(loc, srq_type_aid)
            if let Location::Target = loc
                && let UItem::Ship(projectee_ship) = projectee_item =>
        {
            match projectee_ship.get_ship_kind().try_into() {
                Ok(loc_kind) => {
                    let fit_uid = projectee_ship.get_fit_uid();
                    let cmod = CtxItemModifier::with_fit_item(*rmod, fit_uid, projectee_uid);
                    let key = AffecteeKeyLocSrq::new(fit_uid, loc_kind, srq_type_aid, cmod.rmod.body.affectee_attr_rid);
                    process_cmod::<OP, _>(key, rmod_id, &cmod, &mut reg_cmods.loc_srq, &mut reg_cmods.by_aspec);
                    true
                }
                _ => false,
            }
        }
        _ => false,
    }
}
