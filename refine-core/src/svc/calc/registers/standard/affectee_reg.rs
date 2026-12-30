use crate::{
    rd::RItemBase,
    svc::{
        SvcCtx,
        calc::{
            CtxModKey, LocationKind,
            registers::{
                RawModStorage, RegOp, process_entry,
                standard::{
                    affectee_key::{
                        AffecteeKey, AffecteeKeyLoc, AffecteeKeyLocGrp, AffecteeKeyLocSrq, AffecteeKeyRoot,
                    },
                    affectee_mods::AffecteeMods,
                    data::StandardRegister,
                },
            },
        },
    },
    ud::{UFitId, UItem, UItemId, ULoadedItemView},
};

impl StandardRegister {
    // Query methods
    pub(in crate::svc::calc) fn iter_loc_affectees(
        &self,
        fit_uid: UFitId,
        loc_kind: LocationKind,
    ) -> impl ExactSizeIterator<Item = UItemId> {
        self.affectee_loc.get(&(fit_uid, loc_kind)).copied()
    }
    // Modification methods
    pub(in crate::svc::calc) fn process_affectee<const OP: RegOp>(
        &mut self,
        ctx: &SvcCtx,
        rmods: &RawModStorage,
        item_uid: UItemId,
        loaded: ULoadedItemView,
    ) {
        let item = loaded.item;
        if OP == RegOp::Unreg
            && let UItem::Ship(ship) = item
        {
            self.process_affectee_for_fleet::<OP>(ctx, rmods, item_uid, ship);
        }
        // Let existing projections know their projectee got updated
        self.process_affectee_for_proj::<OP>(ctx.rmt(), rmods, item_uid, item);
        // Past this point we process data only for fit-related items
        let Some(fit_uid) = item.get_fit_uid() else {
            return;
        };
        let item_rib = loaded.rib;
        let srqs = &item_rib.srqs;
        let root_loc_kind = item.get_root_loc_kind();
        if let Some(root_loc_kind) = root_loc_kind {
            process_entry::<OP, _, _>(&mut self.affectee_root, (fit_uid, root_loc_kind), item_uid);
        }
        if item.is_on_char_root() {
            self.process_affectee_loc::<OP>(fit_uid, LocationKind::Character, item_uid, item_rib);
        }
        // Ship and structure roots hold the same item kinds
        if item.is_on_ship_root() {
            match ctx.u_data.fits.get(fit_uid).ship_kind.try_into() {
                Ok(loc_kind) => self.process_affectee_loc::<OP>(fit_uid, loc_kind, item_uid, item_rib),
                Err(_) => process_entry::<OP, _, _>(&mut self.affectee_loc_parked, fit_uid, item_uid),
            }
        }
        if item.is_owner_modifiable() {
            for &srq_type_aid in srqs.keys() {
                process_entry::<OP, _, _>(&mut self.affectee_own_srq, (fit_uid, srq_type_aid), item_uid);
            }
        }
        // Buff-related processing
        if let Some(item_list_rids) = item.get_proj_buff_item_lists()
            && !item_list_rids.is_empty()
        {
            for &item_list_rid in item_list_rids {
                process_entry::<OP, _, _>(&mut self.affectee_buffable, (fit_uid, item_list_rid), item_uid);
            }
            let ship = match item {
                UItem::Ship(ship) if let Ok(loc_kind) = ship.get_ship_kind().try_into() => {
                    for &item_list_rid in item_list_rids {
                        process_entry::<OP, _, _>(
                            &mut self.affectee_buffable_ships,
                            item_list_rid,
                            (ship.get_fit_uid(), item_uid, loc_kind),
                        );
                    }
                    Some(ship)
                }
                _ => None,
            };
            self.process_affectee_for_sw_buff::<OP>(ctx.rmt(), rmods, item_uid, ship, item_list_rids);
            self.process_affectee_for_fw_buff::<OP>(ctx.rmt(), rmods, item_uid, ship, fit_uid, item_list_rids);
        }
        if OP == RegOp::Reg
            && let UItem::Ship(ship) = item
        {
            self.process_affectee_for_fleet::<OP>(ctx, rmods, item_uid, ship);
        }
    }
    fn process_affectee_loc<const OP: RegOp>(
        &mut self,
        fit_uid: UFitId,
        loc_kind: LocationKind,
        item_uid: UItemId,
        item_rib: &RItemBase,
    ) {
        process_entry::<OP, _, _>(&mut self.affectee_loc, (fit_uid, loc_kind), item_uid);
        process_entry::<OP, _, _>(
            &mut self.affectee_loc_grp,
            (fit_uid, loc_kind, item_rib.grp_id),
            item_uid,
        );
        for &srq_type_aid in item_rib.srqs.keys() {
            process_entry::<OP, _, _>(&mut self.affectee_loc_srq, (fit_uid, loc_kind, srq_type_aid), item_uid);
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Ship kind switching
////////////////////////////////////////////////////////////////////////////////////////////////////
impl StandardRegister {
    // Called before a ship's registration, which collects modifiers to invalidate whose affectees
    // include the items registered here
    pub(in crate::svc::calc) fn activate_fit_loc(
        &mut self,
        ctx: &SvcCtx,
        rmods: &RawModStorage,
        fit_uid: UFitId,
        loc_kind: LocationKind,
    ) {
        for item_uid in self.affectee_loc_parked.remove_key(&fit_uid) {
            let item_rib = ctx.u_data.items.get(item_uid).get_r_item_base().unwrap();
            self.process_affectee_loc::<{ RegOp::Reg }>(fit_uid, loc_kind, item_uid, item_rib);
        }
        if let LocationKind::Structure = loc_kind {
            self.move_ship_mods(ctx, rmods, fit_uid, LocationKind::Ship, LocationKind::Structure);
        }
    }
    // Called after a ship's unregistration, once the affectees of the modifiers it collected are
    // invalidated
    pub(in crate::svc::calc) fn deactivate_fit_loc(
        &mut self,
        ctx: &SvcCtx,
        rmods: &RawModStorage,
        fit_uid: UFitId,
        loc_kind: LocationKind,
    ) {
        if let LocationKind::Structure = loc_kind {
            self.move_ship_mods(ctx, rmods, fit_uid, LocationKind::Structure, LocationKind::Ship);
        }
        for item_uid in self.affectee_loc.remove_key(&(fit_uid, loc_kind)) {
            let item_rib = ctx.u_data.items.get(item_uid).get_r_item_base().unwrap();
            process_entry::<{ RegOp::Unreg }, _, _>(
                &mut self.affectee_loc_grp,
                (fit_uid, loc_kind, item_rib.grp_id),
                item_uid,
            );
            for &srq_type_aid in item_rib.srqs.keys() {
                process_entry::<{ RegOp::Unreg }, _, _>(
                    &mut self.affectee_loc_srq,
                    (fit_uid, loc_kind, srq_type_aid),
                    item_uid,
                );
            }
            self.affectee_loc_parked.add_entry(fit_uid, item_uid);
        }
    }
    // Modifiers with ship location which come from ship or items on it are stored under structure
    // location while ship is of structure kind. This method moves them when ship kind changes.
    fn move_ship_mods(
        &mut self,
        ctx: &SvcCtx,
        rmods: &RawModStorage,
        fit_uid: UFitId,
        from: LocationKind,
        to: LocationKind,
    ) {
        let filter = |ckey: &CtxModKey| match ckey {
            CtxModKey::Item(rmod_id, _) => rmods
                .get_rmod(ctx.rmt(), *rmod_id)
                .modifies_struct_via_ship_loc(ctx.u_data),
            // Skills do not register their modifiers
            CtxModKey::Skill(..) => false,
        };
        let is_source =
            |key_fit_uid: UFitId, key_loc_kind: LocationKind| key_fit_uid == fit_uid && key_loc_kind == from;
        move_ckeys(
            &mut self.cmods.root,
            |key| is_source(key.fit_uid, key.loc_kind).then_some(AffecteeKeyRoot { loc_kind: to, ..*key }),
            filter,
        );
        move_ckeys(
            &mut self.cmods.loc,
            |key| is_source(key.fit_uid, key.loc_kind).then_some(AffecteeKeyLoc { loc_kind: to, ..*key }),
            filter,
        );
        move_ckeys(
            &mut self.cmods.loc_grp,
            |key| is_source(key.fit_uid, key.loc_kind).then_some(AffecteeKeyLocGrp { loc_kind: to, ..*key }),
            filter,
        );
        move_ckeys(
            &mut self.cmods.loc_srq,
            |key| is_source(key.fit_uid, key.loc_kind).then_some(AffecteeKeyLocSrq { loc_kind: to, ..*key }),
            filter,
        );
    }
}

fn move_ckeys<K, KF, FF>(storage: &mut AffecteeMods<K>, make_new_key: KF, filter: FF)
where
    K: AffecteeKey,
    KF: Fn(&K) -> Option<K>,
    FF: Fn(&CtxModKey) -> bool,
{
    let mut moved = Vec::new();
    for (&old_key, ckeys) in storage.iter() {
        if let Some(new_key) = make_new_key(&old_key) {
            moved.extend(ckeys.filter(|ckey| filter(ckey)).map(|&ckey| (old_key, new_key, ckey)));
        }
    }
    for (old_key, new_key, ckey) in moved {
        storage.remove_entry(old_key, &ckey);
        storage.add_entry(new_key, ckey);
    }
}
