use crate::{
    api::fit::opt_dmg::measure::OptDmgCandidate,
    sol::SolCore,
    ud::{UFitId, UItemId},
};

/// Candidates which are fitted, in the order they were added.
#[derive(Default)]
pub(in crate::api::fit::opt_dmg) struct OptDmgFitted {
    items: Vec<(usize, UItemId)>,
}

impl OptDmgFitted {
    pub(in crate::api::fit::opt_dmg) fn get_last_uid(&self) -> Option<UItemId> {
        self.items.last().map(|(_, item_uid)| *item_uid)
    }
}

impl SolCore {
    /// Makes only the passed candidates fitted, changing only what differs. The same candidate can
    /// be passed several times.
    ///
    /// Returns bool which tells if operation succeeded or failed.
    pub(in crate::api::fit::opt_dmg) fn set_opt_dmg_fitted(
        &mut self,
        fit_uid: UFitId,
        candidates: &[OptDmgCandidate],
        fitted: &mut OptDmgFitted,
        indexes: impl Iterator<Item = usize>,
    ) -> bool {
        let mut missing: Vec<usize> = indexes.collect();
        // Items take first free positions. If one is removed, those which were added after it can
        // be past the last slot while there is a free one, so they are removed too
        let kept_count = fitted
            .items
            .iter()
            .take_while(|(index, _)| match missing.iter().position(|v| v == index) {
                Some(position) => {
                    missing.remove(position);
                    true
                }
                None => false,
            })
            .count();
        for (_, item_uid) in fitted.items.drain(kept_count..) {
            self.remove_opt_dmg_item(item_uid);
        }
        for index in missing {
            match self.add_opt_dmg_item(fit_uid, &candidates[index].item) {
                Some(item_uid) => fitted.items.push((index, item_uid)),
                None => return false,
            }
        }
        true
    }
}
