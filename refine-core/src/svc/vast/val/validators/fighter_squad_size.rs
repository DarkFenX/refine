use itertools::Itertools;

use crate::{
    CountNz, ItemId,
    svc::{
        SvcCtx,
        vast::{VastFitData, val::ValOptionEnabledInt},
    },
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
pub struct ValFighterSquadSizeIssue {
    /// Fighters and info about failed validation.
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::KeyValueMap<_>"))]
    pub fighters: Vec<ValFighterSquadSizeFighterInfo>,
}

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct ValFighterSquadSizeFighterInfo {
    pub fighter_id: ItemId,
    /// Current squad size.
    pub size: CountNz,
    /// Max allowed squad size.
    pub max_size: CountNz,
}

impl ValIssueItemIterator for ValFighterSquadSizeIssue {
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId> {
        self.fighters.iter().map(|fighter| fighter.fighter_id)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Validators
////////////////////////////////////////////////////////////////////////////////////////////////////
impl VastFitData {
    // Fast validations
    pub(in crate::svc::vast::val) fn validate_fighter_squad_size_fast(&self, opts: &ValOptionEnabledInt) -> bool {
        match opts.kfs_items.is_empty() {
            true => self.fighter_squad_size.is_empty(),
            false => self.fighter_squad_size.difference(&opts.kfs_items).next().is_none(),
        }
    }
    // Verbose validations
    pub(in crate::svc::vast::val) fn validate_fighter_squad_size_verbose(
        &self,
        opts: &ValOptionEnabledInt,
        ctx: &SvcCtx,
    ) -> ValResult<ValFighterSquadSizeIssue> {
        let fighters = self
            .fighter_squad_size
            .iter()
            .filter_map(
                |(&fighter_uid, fighter_info)| match opts.kfs_items.contains(&fighter_uid) {
                    true => None,
                    false => Some(ValFighterSquadSizeFighterInfo {
                        fighter_id: ctx.u_data.items.get_id_by_uid(fighter_uid),
                        size: fighter_info.size,
                        max_size: fighter_info.max_size,
                    }),
                },
            )
            .collect_vec();
        match fighters.is_empty() {
            true => ValResult::Passed,
            false => ValResult::Failed(ValFighterSquadSizeIssue { fighters }),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Helpers
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(in crate::svc::vast) struct ValFighterSquadSizeFighterStored {
    pub(in crate::svc::vast) size: CountNz,
    pub(in crate::svc::vast) max_size: CountNz,
}
