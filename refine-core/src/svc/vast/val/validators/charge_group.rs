use crate::{
    ItemGrpId, ItemId,
    rd::RItemBase,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UItemId,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde::Serialize),
    serde(transparent)
)]
#[derive(Clone)]
pub struct ValChargeGroupIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub charges: Vec<ValChargeGroupChargeInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Clone)]
pub struct ValChargeGroupChargeInfo {
    /// Charge item ID.
    pub charge_item_id: ItemId,
    /// Parent module item ID.
    pub parent_item_id: ItemId,
    /// Group ID of current charge.
    pub charge_group_id: ItemGrpId,
    /// Group IDs allowed by containing module.
    pub allowed_group_ids: Vec<ItemGrpId>,
}

impl ValIssueItemIterator for ValChargeGroupIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.charges.iter().map(|charge| charge.charge_item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_charge_group_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.charge_group.is_empty(),
            false => self.charge_group.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_charge_group_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValChargeGroupIssue> {
        let mut charges = Vec::new();
        for (&charge_uid, &cont_uid) in self.charge_group.difference(&opts.kfs_items) {
            charges.push(ValChargeGroupChargeInfo {
                charge_item_id: ctx.u_data.items.get_id_by_uid(charge_uid),
                parent_item_id: ctx.u_data.items.get_id_by_uid(cont_uid),
                charge_group_id: ItemGrpId::from_aid(
                    ctx.u_data.items.get(charge_uid).get_r_item_base().unwrap().grp_id,
                ),
                allowed_group_ids: ctx
                    .u_data
                    .items
                    .get(cont_uid)
                    .get_r_item_base()
                    .unwrap()
                    .charge_limit
                    .group_ids
                    .iter()
                    .map(|&grp_aid| ItemGrpId::from_aid(grp_aid))
                    .collect(),
            });
        }
        match charges.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValChargeGroupIssue { charges }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    pub(in crate::svc::vast) fn handle_charge_group_add(
        &mut self,
        cont_uid: UItemId,
        cont_rib: &RItemBase,
        charge_uid: UItemId,
        charge_rib: &RItemBase,
    ) {
        if is_charge_group_mismatch(cont_rib, charge_rib) {
            self.charge_group.insert(charge_uid, cont_uid);
        }
    }
}

pub(crate) fn is_charge_group_mismatch(cont_rib: &RItemBase, charge_rib: &RItemBase) -> bool {
    !cont_rib.charge_limit.accepts_charge(charge_rib.grp_id)
}
