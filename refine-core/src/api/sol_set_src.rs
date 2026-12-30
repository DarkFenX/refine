use std::sync::Arc;

use itertools::Itertools;

use crate::{
    RemoveMode, SolOwned, Src,
    sol::SolCore,
    ud::{UItem, UItemId, USkillKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolOwned {
    /// Switch to another source, reloading all the items using its data.
    ///
    /// Not possible within a transaction, since switching source can't be rolled back.
    pub fn set_src(&mut self, src: &Src) {
        let sol = self.inner_mut();
        if Arc::ptr_eq(&sol.u_data.src.inner, &src.inner) {
            return;
        }
        // Everything is removed the same way as by user, and rollbacks put it back using new data.
        // Ships and skills are removed last and put back first, since they are processed faster
        // when there are no items they could affect
        let items_savepoint = sol.internal_tx_savepoint();
        sol.remove_items_except_ships();
        let skill_keys = sol.get_skill_keys();
        for &skill_key in skill_keys.iter() {
            sol.svc.notify_skill_unloaded(&sol.u_data, skill_key);
        }
        let ships_savepoint = sol.internal_tx_savepoint();
        sol.remove_ships();
        sol.u_data.src = src.clone();
        sol.svc.notify_src_changed();
        for item in sol.u_data.items.values_mut() {
            item.r_data_changed(sol.u_data.src.get_rd());
        }
        for fit in sol.u_data.fits.values_mut() {
            fit.skills.r_data_changed(sol.u_data.src.get_rd());
        }
        sol.internal_tx_rollback(ships_savepoint);
        for &skill_key in skill_keys.iter() {
            sol.svc.notify_skill_loaded(&sol.u_data, skill_key);
        }
        sol.internal_tx_rollback(items_savepoint);
        sol.add_autocharges();
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn remove_items_except_ships(&mut self) {
        // Autocharges are defined by the source, so they are not put back
        for fighter_uid in self.get_fighter_uids() {
            SolCore::util_remove_item_autocharges(
                &mut self.u_data,
                &mut self.svc,
                fighter_uid,
                &mut self.reuse.eupdates,
            );
        }
        // Projections go first, so that they are put back last, when radii of all items are known
        let projs = self
            .u_data
            .items
            .iter()
            .filter(|(_, u_item)| !matches!(u_item, UItem::Charge(..)))
            .filter_map(|(item_uid, u_item)| Some((item_uid, u_item.iter_projectees()?)))
            .flat_map(|(item_uid, projectee_uids)| projectee_uids.map(move |projectee_uid| (item_uid, projectee_uid)))
            .collect_vec();
        for (projector_uid, projectee_uid) in projs.into_iter() {
            self.internal_remove_projection(projector_uid, projectee_uid).unwrap();
        }
        let item_uids = self
            .u_data
            .fits
            .values()
            .flat_map(|fit| {
                fit.iter_direct_normal_items()
                    .filter(|&item_uid| Some(item_uid) != fit.ship)
            })
            .chain(self.u_data.sw_effects.iter().copied())
            .chain(self.u_data.proj_effects.iter().copied())
            .collect_vec();
        for item_uid in item_uids.into_iter() {
            self.internal_remove_item(item_uid, RemoveMode::Free).unwrap();
        }
    }
    fn remove_ships(&mut self) {
        for ship_uid in self.u_data.fits.values().filter_map(|fit| fit.ship).collect_vec() {
            self.internal_remove_ship(ship_uid);
        }
    }
    fn add_autocharges(&mut self) {
        for fighter_uid in self.get_fighter_uids() {
            SolCore::util_add_item_autocharges(&mut self.u_data, &mut self.svc, fighter_uid, &mut self.reuse.eupdates);
        }
    }
    fn get_skill_keys(&self) -> Vec<USkillKey> {
        self.u_data
            .fits
            .iter()
            .flat_map(|(fit_uid, fit)| {
                fit.skills
                    .type_ids()
                    .map(move |type_aid| USkillKey::new(fit_uid, type_aid))
            })
            .collect()
    }
    fn get_fighter_uids(&self) -> Vec<UItemId> {
        self.u_data
            .fits
            .values()
            .flat_map(|fit| fit.fighters.iter().copied())
            .collect()
    }
}
