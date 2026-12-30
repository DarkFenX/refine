use crate::{
    rd::{RAttrId, RItemBase},
    svc::{
        AttrSpec,
        calc::{
            ActiveLocations, CtxModKey, LocationKind,
            registers::standard::{
                StandardRegister,
                affectee_key::{
                    AffecteeKeyDirect, AffecteeKeyLoc, AffecteeKeyLocGrp, AffecteeKeyLocSrq, AffecteeKeyOther,
                    AffecteeKeyOwnSrq, AffecteeKeyRoot,
                },
            },
        },
    },
    ud::{UFitId, UFits, UItem, UItemId},
};

impl StandardRegister {
    pub(in crate::svc::calc) fn get_mods_for_affectee(
        &self,
        reuse_ckeys: &mut Vec<CtxModKey>,
        item_uid: UItemId,
        item: &UItem,
        attr_rid: RAttrId,
        fits: &UFits,
    ) {
        let fit_uid = item.get_fit_uid();
        let root_loc = item.get_root_loc_kind();
        let item_rib = item.get_r_item_base().unwrap();
        let item_grp_id = item_rib.grp_id;
        let srqs = &item_rib.srqs;
        self.cmods
            .direct
            .extend_ckeys(reuse_ckeys, &AffecteeKeyDirect::new(item_uid, attr_rid));
        if let Some(other_item_uid) = item.get_other_uid() {
            self.cmods
                .other
                .extend_ckeys(reuse_ckeys, &AffecteeKeyOther::new(other_item_uid, attr_rid));
        }
        if let Some(fit_uid) = fit_uid {
            let fit = fits.get(fit_uid);
            if let Some(root_loc) = root_loc {
                self.cmods
                    .root
                    .extend_ckeys(reuse_ckeys, &AffecteeKeyRoot::new(fit_uid, root_loc, attr_rid));
            }
            for loc_kind in ActiveLocations::new(item, fit) {
                self.cmods
                    .loc
                    .extend_ckeys(reuse_ckeys, &AffecteeKeyLoc::new(fit_uid, loc_kind, attr_rid));
                self.cmods.loc_grp.extend_ckeys(
                    reuse_ckeys,
                    &AffecteeKeyLocGrp::new(fit_uid, loc_kind, item_grp_id, attr_rid),
                );
                if self.cmods.loc_srq.is_attr_known(attr_rid) {
                    for &srq_type_aid in srqs.keys() {
                        self.cmods.loc_srq.extend_ckeys(
                            reuse_ckeys,
                            &AffecteeKeyLocSrq::new(fit_uid, loc_kind, srq_type_aid, attr_rid),
                        );
                    }
                }
            }
            if item.is_owner_modifiable() && self.cmods.own_srq.is_attr_known(attr_rid) {
                for &srq_type_aid in srqs.keys() {
                    self.cmods
                        .own_srq
                        .extend_ckeys(reuse_ckeys, &AffecteeKeyOwnSrq::new(fit_uid, srq_type_aid, attr_rid));
                }
            }
        }
    }
    /// Tells if an attribute of an item is affected because of the item's location.
    pub(in crate::svc::calc) fn has_loc_mods(
        &self,
        fit_uid: UFitId,
        loc_kind: LocationKind,
        item_rib: &RItemBase,
        attr_rid: RAttrId,
    ) -> bool {
        self.cmods
            .loc
            .contains_key(&AffecteeKeyLoc::new(fit_uid, loc_kind, attr_rid))
            || self
                .cmods
                .loc_grp
                .contains_key(&AffecteeKeyLocGrp::new(fit_uid, loc_kind, item_rib.grp_id, attr_rid))
            || item_rib.srqs.keys().any(|&srq_type_aid| {
                self.cmods
                    .loc_srq
                    .contains_key(&AffecteeKeyLocSrq::new(fit_uid, loc_kind, srq_type_aid, attr_rid))
            })
    }
    pub(in crate::svc::calc) fn iter_affector_spec_ckeys(
        &self,
        affector_aspec: AttrSpec,
    ) -> impl ExactSizeIterator<Item = &CtxModKey> {
        self.cmods.by_aspec.get(affector_aspec)
    }
    pub(in crate::svc::calc) fn is_affector_attr_known(&self, attr_rid: RAttrId) -> bool {
        self.cmods.by_aspec.is_attr_known(attr_rid)
    }
}
