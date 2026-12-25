use itertools::Itertools;

use crate::{
    ItemId, PValue,
    def::MAX_SUBCAP_MODULE_VOLUME,
    rd::{RItemBase, RShipKind},
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::UShip,
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(
    feature = "serde",
    cfg_eval,
    serde_with::serde_as,
    derive(serde_tuple::Serialize_tuple)
)]
#[derive(Clone)]
pub struct ValCapitalModIssue {
    /// Modules up to and including this volume are not considered capital.
    pub max_subcap_volume: PValue,
    #[cfg_attr(feature = "serde", serde_as(as = "refine_serde::VecAsMap"))]
    pub module_volumes: Vec<ValCapitalModInfo>,
}

/// Module which breaks the validation and its volume.
#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct ValCapitalModInfo {
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub module_id: ItemId,
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub volume: PValue,
}

impl ValIssueItemIterator for ValCapitalModIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.module_volumes.iter().map(|module| module.module_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_capital_module_fast(
        &self,
        opts: &ValOptionEnabledInt,
        ship: Option<&UShip>,
    ) -> bool {
        if !is_ship_subcap(ship) {
            return true;
        }
        match opts.kfs_items.is_empty() {
            true => self.mods_capital.is_empty(),
            false => self.mods_capital.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_capital_module_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        ship: Option<&UShip>,
    ) -> ValResult<ValCapitalModIssue> {
        if !is_ship_subcap(ship) {
            return ValResult::Passed;
        }
        let module_volumes = self
            .mods_capital
            .iter()
            .filter_map(
                |(&module_uid, &module_volume)| match opts.kfs_items.contains(&module_uid) {
                    true => None,
                    false => Some(ValCapitalModInfo {
                        module_id: ctx.u_data.items.get_id_by_uid(module_uid),
                        volume: module_volume,
                    }),
                },
            )
            .collect_vec();
        match module_volumes.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValCapitalModIssue {
                max_subcap_volume: PValue::from_finite_f64_clamped(MAX_SUBCAP_MODULE_VOLUME),
                module_volumes,
            }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc::vast) fn is_ship_subcap(ship: Option<&UShip>) -> bool {
    let Some(ship) = ship else {
        return false;
    };
    let Some(ship_rib) = ship.get_r_item_base() else {
        return false;
    };
    matches!(ship_rib.ship_kind, Some(RShipKind::Ship))
}

pub(in crate::svc::vast) fn is_capital_module(module_rib: &RItemBase) -> bool {
    matches!(module_rib.item_ship_kind, Some(RShipKind::CapitalShip))
}
