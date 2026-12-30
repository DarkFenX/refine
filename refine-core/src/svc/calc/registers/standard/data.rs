use super::{
    affectee_key::{
        AffecteeKeyDirect, AffecteeKeyLoc, AffecteeKeyLocGrp, AffecteeKeyLocSrq, AffecteeKeyOther, AffecteeKeyOwnSrq,
        AffecteeKeyRoot,
    },
    affectee_mods::AffecteeMods,
    affector_mods::AffectorMods,
};
use crate::{
    ad::{AItemGrpId, AItemId},
    rd::RItemListId,
    svc::{
        EffectSpec,
        calc::{LocationKind, RawModId},
    },
    ud::{UFitId, UItemId},
    util::{RMapRSet, RSet},
};

#[derive(Clone)]
pub(in crate::svc::calc) struct StandardRegister {
    // Items which are holders of a location kind (like char, ship)
    // Map<(affectee fit, affectee location kind), affectee items>
    pub(super) affectee_root: RMapRSet<(UFitId, LocationKind), UItemId>,
    // Items belonging to certain fit and location kind (e.g. char's implants, ship's modules)
    // Map<(affectee fit, affectee location kind), affectee items>
    pub(super) affectee_loc: RMapRSet<(UFitId, LocationKind), UItemId>,
    // Items belonging to certain fit, location kind and group
    // Map<(affectee fit, affectee location kind, affectee group), affectee items>
    pub(super) affectee_loc_grp: RMapRSet<(UFitId, LocationKind, AItemGrpId), UItemId>,
    // Items belonging to certain fit and location kind, and having certain skill requirement
    // Map<(affectee fit, affectee location kind, affectee srq), affectee items>
    pub(super) affectee_loc_srq: RMapRSet<(UFitId, LocationKind, AItemId), UItemId>,
    // Owner-modifiable items which belong to certain fit and have certain skill requirement
    // Map<(affectee fit, affectee srq), affectee item>
    pub(super) affectee_own_srq: RMapRSet<(UFitId, AItemId), UItemId>,
    // While a fit has no ship with appropriate location, items are kept here
    // Map<fit, items on ship or structure root>
    pub(super) affectee_loc_parked: RMapRSet<UFitId, UItemId>,
    // Buff-modifiable items, which belong to certain fit and are on specific item list
    // Map<(affectee fit, item list), affectee item>
    pub(super) affectee_buffable: RMapRSet<(UFitId, RItemListId), UItemId>,
    // Fits which have ships which are modifiable by buffs via specific item list
    // Map<item list, (fit, ship)>
    pub(super) affectee_buffable_ships: RMapRSet<RItemListId, (UFitId, UItemId, LocationKind)>,
    // All projected raw modifiers tracked by register
    // Map<affector effect spec, modifiers>
    pub(super) rmods_proj: RMapRSet<EffectSpec, RawModId>,
    // Fleet modifiers on a per-fit basis
    // Map<affector fit, modifiers>
    pub(super) rmods_fleet: RMapRSet<UFitId, RawModId>,
    // System-wide system effect modifiers
    pub(super) rmods_sw_system: RSet<RawModId>,
    // System-wide buff modifiers
    pub(super) rmods_sw_buff: RSet<RawModId>,
    // Fit-wide buff modifiers
    pub(super) rmods_fw_buff: RMapRSet<UFitId, RawModId>,
    // Child containers
    pub(super) rmods_proj_status: StandardRegisterRawProjStatus,
    pub(super) cmods: StandardRegisterCtxMods,
}
impl StandardRegister {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            affectee_root: RMapRSet::new(),
            affectee_loc: RMapRSet::new(),
            affectee_loc_grp: RMapRSet::new(),
            affectee_loc_srq: RMapRSet::new(),
            affectee_own_srq: RMapRSet::new(),
            affectee_loc_parked: RMapRSet::new(),
            affectee_buffable: RMapRSet::new(),
            affectee_buffable_ships: RMapRSet::new(),
            rmods_proj: RMapRSet::new(),
            rmods_fleet: RMapRSet::new(),
            rmods_sw_system: RSet::new(),
            rmods_sw_buff: RSet::new(),
            rmods_fw_buff: RMapRSet::new(),
            rmods_proj_status: StandardRegisterRawProjStatus::new(),
            cmods: StandardRegisterCtxMods::new(),
        }
    }
    /// Has to be called when there are no modifiers left.
    pub(in crate::svc::calc) fn src_changed(&mut self) {
        // Attributes have different IDs in different sources
        self.cmods.reset_known_attrs();
    }
}

#[derive(Clone)]
pub(super) struct StandardRegisterCtxMods {
    // Modifiers which rely on an item-attribute pair value
    pub(super) by_aspec: AffectorMods,
    // Modifiers which modify item directly
    pub(super) direct: AffecteeMods<AffecteeKeyDirect>,
    // Modifiers which modify 'other' location are always stored here, regardless if they actually
    // modify something or not
    pub(super) other: AffecteeMods<AffecteeKeyOther>,
    // All modifiers which modify root entities (via ship or character reference) are kept here
    pub(super) root: AffecteeMods<AffecteeKeyRoot>,
    // Modifiers influencing all items belonging to certain fit and location kind
    pub(super) loc: AffecteeMods<AffecteeKeyLoc>,
    // Modifiers influencing items belonging to certain fit, location and group
    pub(super) loc_grp: AffecteeMods<AffecteeKeyLocGrp>,
    // Modifiers influencing items belonging to certain fit and location, and having certain skill
    // requirement
    pub(super) loc_srq: AffecteeMods<AffecteeKeyLocSrq>,
    // Modifiers influencing owner-modifiable items belonging to certain fit and having certain
    // skill requirement
    pub(super) own_srq: AffecteeMods<AffecteeKeyOwnSrq>,
}
impl StandardRegisterCtxMods {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            by_aspec: AffectorMods::new(),
            direct: AffecteeMods::new(),
            other: AffecteeMods::new(),
            root: AffecteeMods::new(),
            loc: AffecteeMods::new(),
            loc_grp: AffecteeMods::new(),
            loc_srq: AffecteeMods::new(),
            own_srq: AffecteeMods::new(),
        }
    }
    pub(super) fn reset_known_attrs(&mut self) {
        let Self {
            by_aspec: _,
            direct,
            other,
            root,
            loc,
            loc_grp,
            loc_srq,
            own_srq,
        } = self;
        direct.reset_known_attrs();
        other.reset_known_attrs();
        root.reset_known_attrs();
        loc.reset_known_attrs();
        loc_grp.reset_known_attrs();
        loc_srq.reset_known_attrs();
        own_srq.reset_known_attrs();
    }
}

#[derive(Clone)]
pub(super) struct StandardRegisterRawProjStatus {
    // Valid item-targeted modifiers which target eligible item kind, with projectee item passing
    // all the checks
    // Map<projectee item, modifiers>
    pub(super) active: RMapRSet<UItemId, RawModId>,
    // Valid item-targeted modifiers which target eligible item kind, with projectee item failing
    // some checks, and thus modifiers being inactive
    // Map<projectee item, modifiers>
    pub(super) inactive: RMapRSet<UItemId, RawModId>,
}
impl StandardRegisterRawProjStatus {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            active: RMapRSet::new(),
            inactive: RMapRSet::new(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        svc::calc::{CtxModKey, registers::RawModStorage},
        ud::{UData, UShipKind},
    };

    impl StandardRegister {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData, rmods: &RawModStorage) -> DebugResult {
            let Self {
                affectee_root,
                affectee_loc,
                affectee_loc_grp,
                affectee_loc_srq,
                affectee_own_srq,
                affectee_loc_parked,
                affectee_buffable,
                affectee_buffable_ships,
                rmods_proj,
                rmods_fleet,
                rmods_sw_system,
                rmods_sw_buff,
                rmods_fw_buff,
                rmods_proj_status,
                cmods,
            } = self;
            for ((fit_uid, _), item_uids) in affectee_root.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for ((fit_uid, _), item_uids) in affectee_loc.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for ((fit_uid, _, _), item_uids) in affectee_loc_grp.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for ((fit_uid, _, _), item_uids) in affectee_loc_srq.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for ((fit_uid, _), item_uids) in affectee_own_srq.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            // Items on ship or structure root are under the location of fit's ship or parked, not
            // both
            for (fit_uid, fit) in u_data.fits.iter() {
                let Ok(loc_kind) = fit.ship_kind.try_into() else {
                    continue;
                };
                let Some(ship_uid) = fit.ship else {
                    return Err(Default::default());
                };
                if !affectee_root.contains_entry(&(fit_uid, loc_kind), &ship_uid)
                    || affectee_loc_parked.get(&fit_uid).len() > 0
                {
                    return Err(Default::default());
                }
            }
            for (fit_uid, item_uids) in affectee_loc_parked.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            let check_loc_kind = |fit_uid: &UFitId, loc_kind: &LocationKind| match loc_kind {
                LocationKind::Character => true,
                _ => u_data.fits.get(*fit_uid).ship_kind.try_into() == Ok(*loc_kind),
            };
            if affectee_loc
                .iter()
                .any(|((fit_uid, loc_kind), _)| !check_loc_kind(fit_uid, loc_kind))
                || affectee_loc_grp
                    .iter()
                    .any(|((fit_uid, loc_kind, _), _)| !check_loc_kind(fit_uid, loc_kind))
                || affectee_loc_srq
                    .iter()
                    .any(|((fit_uid, loc_kind, _), _)| !check_loc_kind(fit_uid, loc_kind))
            {
                return Err(Default::default());
            }
            for ((fit_uid, _), item_uids) in affectee_buffable.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for afectee_infos in affectee_buffable_ships.values() {
                for (fit_uid, item_uid, _) in afectee_infos {
                    fit_uid.consistency_check(u_data)?;
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            for (espec, rmod_ids) in rmods_proj.iter() {
                espec.consistency_check(u_data, true)?;
                for &rmod_id in rmod_ids {
                    rmod_id.consistency_check(u_data, rmods)?;
                }
            }
            for (fit_uid, rmod_ids) in rmods_fleet.iter() {
                fit_uid.consistency_check(u_data)?;
                for &rmod_id in rmod_ids {
                    rmod_id.consistency_check(u_data, rmods)?;
                }
            }
            for &rmod_id in rmods_sw_system.iter() {
                rmod_id.consistency_check(u_data, rmods)?;
            }
            for &rmod_id in rmods_sw_buff.iter() {
                rmod_id.consistency_check(u_data, rmods)?;
            }
            for (fit_uid, rmod_ids) in rmods_fw_buff.iter() {
                fit_uid.consistency_check(u_data)?;
                for &rmod_id in rmod_ids {
                    rmod_id.consistency_check(u_data, rmods)?;
                }
            }
            for (&projectee_uid, rmod_ids) in rmods_proj_status.active.iter() {
                // Projectees don't have to be loaded for an entry to be added here
                projectee_uid.consistency_check(u_data, false)?;
                for &rmod_id in rmod_ids {
                    rmod_id.consistency_check(u_data, rmods)?;
                }
            }
            for (&projectee_uid, rmod_ids) in rmods_proj_status.inactive.iter() {
                // Projectees don't have to be loaded for an entry to be added here
                projectee_uid.consistency_check(u_data, false)?;
                for &rmod_id in rmod_ids {
                    rmod_id.consistency_check(u_data, rmods)?;
                }
            }
            cmods.by_aspec.consistency_check(u_data, rmods)?;
            cmods.direct.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.direct.iter() {
                // Sometimes direct modifications can target non-loaded items (e.g. drones)
                key.affectee_uid.consistency_check(u_data, false)?;
                for ckey in ckeys {
                    ckey.consistency_check(u_data, rmods)?;
                }
            }
            cmods.other.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.other.iter() {
                key.affector_uid.consistency_check(u_data, true)?;
                for ckey in ckeys {
                    ckey.consistency_check(u_data, rmods)?;
                }
            }
            cmods.root.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.root.iter() {
                key.fit_uid.consistency_check(u_data)?;
                for ckey in ckeys {
                    check_ckey(u_data, rmods, &key.fit_uid, &key.loc_kind, ckey)?;
                }
            }
            cmods.loc.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.loc.iter() {
                key.fit_uid.consistency_check(u_data)?;
                for ckey in ckeys {
                    check_ckey(u_data, rmods, &key.fit_uid, &key.loc_kind, ckey)?;
                }
            }
            cmods.loc_grp.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.loc_grp.iter() {
                key.fit_uid.consistency_check(u_data)?;
                for ckey in ckeys {
                    check_ckey(u_data, rmods, &key.fit_uid, &key.loc_kind, ckey)?;
                }
            }
            cmods.loc_srq.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.loc_srq.iter() {
                key.fit_uid.consistency_check(u_data)?;
                for ckey in ckeys {
                    check_ckey(u_data, rmods, &key.fit_uid, &key.loc_kind, ckey)?;
                }
            }
            cmods.own_srq.known_attrs_consistency_check()?;
            for (key, ckeys) in cmods.own_srq.iter() {
                key.fit_uid.consistency_check(u_data)?;
                for ckey in ckeys {
                    ckey.consistency_check(u_data, rmods)?;
                }
            }
            Ok(())
        }
    }
    fn check_ckey(
        u_data: &UData,
        rmods: &RawModStorage,
        fit_uid: &UFitId,
        loc_kind: &LocationKind,
        ckey: &CtxModKey,
    ) -> DebugResult {
        ckey.consistency_check(u_data, rmods)?;
        if let CtxModKey::Item(rmod_id, _) = ckey
            && rmods
                .get_rmod(u_data.get_rd().get_rmod_templates(), *rmod_id)
                .modifies_struct_via_ship_loc(u_data)
        {
            let expected_loc_kind = match u_data.fits.get(*fit_uid).ship_kind {
                UShipKind::Structure => LocationKind::Structure,
                _ => LocationKind::Ship,
            };
            if *loc_kind != expected_loc_kind {
                return Err(Default::default());
            }
        }
        Ok(())
    }
}
