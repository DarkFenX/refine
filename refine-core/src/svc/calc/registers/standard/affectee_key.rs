use std::hash::Hash;

use crate::{
    ad::{AItemGrpId, AItemId},
    rd::RAttrId,
    svc::calc::LocationKind,
    ud::{UFitId, UItemId},
};

/// Defines what a modifier affects.
pub(super) trait AffecteeKey: Copy + Eq + Hash {
    fn get_attr_rid(&self) -> RAttrId;
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Direct
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyDirect {
    pub(super) affectee_uid: UItemId,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyDirect {
    pub(super) fn new(affectee_uid: UItemId, attr_rid: RAttrId) -> Self {
        Self { affectee_uid, attr_rid }
    }
}
impl AffecteeKey for AffecteeKeyDirect {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Other
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyOther {
    pub(super) affector_uid: UItemId,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyOther {
    pub(super) fn new(affector_uid: UItemId, attr_rid: RAttrId) -> Self {
        Self { affector_uid, attr_rid }
    }
}
impl AffecteeKey for AffecteeKeyOther {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Root
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyRoot {
    pub(super) fit_uid: UFitId,
    pub(super) loc_kind: LocationKind,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyRoot {
    pub(super) fn new(fit_uid: UFitId, loc_kind: LocationKind, attr_rid: RAttrId) -> Self {
        Self {
            fit_uid,
            loc_kind,
            attr_rid,
        }
    }
}
impl AffecteeKey for AffecteeKeyRoot {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Location
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyLoc {
    pub(super) fit_uid: UFitId,
    pub(super) loc_kind: LocationKind,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyLoc {
    pub(super) fn new(fit_uid: UFitId, loc_kind: LocationKind, attr_rid: RAttrId) -> Self {
        Self {
            fit_uid,
            loc_kind,
            attr_rid,
        }
    }
}
impl AffecteeKey for AffecteeKeyLoc {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Location + group
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyLocGrp {
    pub(super) fit_uid: UFitId,
    pub(super) loc_kind: LocationKind,
    pub(super) item_grp_id: AItemGrpId,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyLocGrp {
    pub(super) fn new(fit_uid: UFitId, loc_kind: LocationKind, item_grp_id: AItemGrpId, attr_rid: RAttrId) -> Self {
        Self {
            fit_uid,
            loc_kind,
            item_grp_id,
            attr_rid,
        }
    }
}
impl AffecteeKey for AffecteeKeyLocGrp {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Location + skill requirement
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyLocSrq {
    pub(super) fit_uid: UFitId,
    pub(super) loc_kind: LocationKind,
    pub(super) srq_type_aid: AItemId,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyLocSrq {
    pub(super) fn new(fit_uid: UFitId, loc_kind: LocationKind, srq_type_aid: AItemId, attr_rid: RAttrId) -> Self {
        Self {
            fit_uid,
            loc_kind,
            srq_type_aid,
            attr_rid,
        }
    }
}
impl AffecteeKey for AffecteeKeyLocSrq {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Owner + skill requirement
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct AffecteeKeyOwnSrq {
    pub(super) fit_uid: UFitId,
    pub(super) srq_type_aid: AItemId,
    pub(super) attr_rid: RAttrId,
}
impl AffecteeKeyOwnSrq {
    pub(super) fn new(fit_uid: UFitId, srq_type_aid: AItemId, attr_rid: RAttrId) -> Self {
        Self {
            fit_uid,
            srq_type_aid,
            attr_rid,
        }
    }
}
impl AffecteeKey for AffecteeKeyOwnSrq {
    #[inline(always)]
    fn get_attr_rid(&self) -> RAttrId {
        self.attr_rid
    }
}
