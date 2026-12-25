use crate::{
    ItemId,
    ad::AItemId,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
    ud::{UFit, UShip},
    val::{ValIssueItemIterator, ValResult},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Result
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Fails when a ship which can't have a stance but has one.
#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValShipStanceIssue {
    /// Stance item ID.
    pub stance_item_id: ItemId,
}

impl ValIssueItemIterator for ValShipStanceIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        std::iter::once(self.stance_item_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_ship_stance_fast(
        &self,
        opts: &ValOptionEnabledInt,
        fit: &UFit,
        ship: Option<&UShip>,
    ) -> bool {
        let Some(stance_uid) = fit.stance else {
            return true;
        };
        stanceable_matcher(ship) || opts.kfs_items.contains(&stance_uid)
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_ship_stance_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
        fit: &UFit,
        ship: Option<&UShip>,
    ) -> ValResult<ValShipStanceIssue> {
        let Some(stance_uid) = fit.stance else {
            return ValResult::Passed;
        };
        if stanceable_matcher(ship) {
            return ValResult::Passed;
        }
        if opts.kfs_items.contains(&stance_uid) {
            return ValResult::Passed;
        }
        ValResult::Failed(ValShipStanceIssue {
            stance_item_id: ctx.u_data.items.get_id_by_uid(stance_uid),
        })
    }
}

fn stanceable_matcher(ship: Option<&UShip>) -> bool {
    let Some(ship) = ship else {
        return false;
    };
    matches!(
        ship.get_type_aid(),
        AItemId::CONFESSOR | AItemId::HECATE | AItemId::JACKDAW | AItemId::SVIPUL | AItemId::SKUA | AItemId::ANHINGA
    )
}
