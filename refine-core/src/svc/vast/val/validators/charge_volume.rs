use crate::{
    ItemId, PValue,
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
pub struct ValChargeVolumeIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub charges: Vec<ValChargeVolumeChargeInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValChargeVolumeChargeInfo {
    /// Charge item ID.
    pub charge_item_id: ItemId,
    /// Parent module item ID.
    pub parent_item_id: ItemId,
    /// Volume of current charge.
    pub charge_volume: PValue,
    /// Maximum charge volume allowed by its parent module.
    pub max_volume: PValue,
}

impl ValIssueItemIterator for ValChargeVolumeIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.charges.iter().map(|charge| charge.charge_item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_charge_volume_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.charge_volume.is_empty(),
            false => self.charge_volume.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_charge_volume_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValChargeVolumeIssue> {
        let mut charges = Vec::new();
        for (&charge_uid, &cont_uid) in self.charge_volume.difference(&opts.kfs_items) {
            charges.push(ValChargeVolumeChargeInfo {
                charge_item_id: ctx.u_data.items.get_id_by_uid(charge_uid),
                parent_item_id: ctx.u_data.items.get_id_by_uid(cont_uid),
                charge_volume: ctx.u_data.items.get(charge_uid).get_r_item_base().unwrap().volume,
                max_volume: ctx.u_data.items.get(cont_uid).get_r_item_base().unwrap().capacity,
            });
        }
        match charges.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValChargeVolumeIssue { charges }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    pub(in crate::svc::vast) fn handle_charge_volume_add(
        &mut self,
        cont_uid: UItemId,
        cont_rib: &RItemBase,
        charge_uid: UItemId,
        charge_rib: &RItemBase,
    ) {
        if is_charge_volume_mismatch(cont_rib, charge_rib) {
            self.charge_volume.insert(charge_uid, cont_uid);
        }
    }
}

pub(crate) fn is_charge_volume_mismatch(cont_rib: &RItemBase, charge_rib: &RItemBase) -> bool {
    cont_rib.capacity < charge_rib.volume
}
