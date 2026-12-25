use crate::{
    ItemId, Value,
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
pub struct ValChargeSizeIssue {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub charges: Vec<ValChargeSizeChargeInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValChargeSizeChargeInfo {
    /// Charge item ID.
    pub charge_item_id: ItemId,
    /// Parent module item ID.
    pub parent_item_id: ItemId,
    /// Size attribute value of current charge.
    pub charge_size: Value,
    /// Size value allowed by module.
    pub allowed_size: Value,
}

impl ValIssueItemIterator for ValChargeSizeIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.charges.iter().map(|charge| charge.charge_item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_charge_size_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.charge_size.is_empty(),
            false => self.charge_size.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_charge_size_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValChargeSizeIssue> {
        let mut charges = Vec::new();
        for (&charge_uid, &cont_uid) in self.charge_size.difference(&opts.kfs_items) {
            charges.push(ValChargeSizeChargeInfo {
                charge_item_id: ctx.u_data.items.get_id_by_uid(charge_uid),
                parent_item_id: ctx.u_data.items.get_id_by_uid(cont_uid),
                charge_size: get_charge_size(ctx.u_data.items.get(charge_uid).get_r_item_base().unwrap()),
                allowed_size: ctx
                    .u_data
                    .items
                    .get(cont_uid)
                    .get_r_item_base()
                    .unwrap()
                    .charge_size
                    .unwrap(),
            });
        }
        match charges.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValChargeSizeIssue { charges }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    pub(in crate::svc::vast) fn handle_charge_size_add(
        &mut self,
        cont_uid: UItemId,
        cont_rib: &RItemBase,
        charge_uid: UItemId,
        charge_rib: &RItemBase,
    ) {
        if is_charge_size_mismatch(cont_rib, charge_rib) {
            self.charge_size.insert(charge_uid, cont_uid);
        }
    }
}

// Charge size mismatch happens when parent module requires some charge size
pub(crate) fn is_charge_size_mismatch(cont_rib: &RItemBase, charge_rib: &RItemBase) -> bool {
    match cont_rib.charge_size {
        Some(cont_size) => cont_size != get_charge_size(charge_rib),
        None => false,
    }
}

fn get_charge_size(charge_rib: &RItemBase) -> Value {
    // Some charges have size not specified, their size is implied 0 (e.g. cap charges 25 which fit
    // into small ancillary shield boosters)
    charge_rib.charge_size.unwrap_or(Value::ZERO)
}
