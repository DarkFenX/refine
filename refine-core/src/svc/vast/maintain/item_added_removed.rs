use crate::{
    svc::vast::Vast,
    ud::{UData, UItem, UItemId},
};

impl Vast {
    pub(in crate::svc) fn item_added(&mut self, u_data: &UData, item_uid: UItemId, item: &UItem) {
        if !item.is_loaded() {
            match item.get_fit_uid() {
                Some(fit_uid) => {
                    let fit_data = self.get_fit_data_mut(fit_uid);
                    fit_data.not_loaded_items.insert(item_uid);
                }
                None => {
                    self.not_loaded.insert(item_uid);
                }
            }
        }
        // Ship type is known regardless of ship being loaded, during loads/unloads it is updated
        // separately
        if let UItem::Ship(ship) = item {
            let fit_data = self.get_fit_data_mut(ship.get_fit_uid());
            fit_data.refresh_ship_limit_mismatches(u_data, Some(ship.get_type_aid()), None);
        }
    }
    pub(in crate::svc) fn item_removed(&mut self, u_data: &UData, item_uid: UItemId, item: &UItem) {
        if !item.is_loaded() {
            match item.get_fit_uid() {
                Some(fit_uid) => {
                    let fit_data = self.get_fit_data_mut(fit_uid);
                    fit_data.not_loaded_items.remove(&item_uid);
                }
                None => {
                    self.not_loaded.remove(&item_uid);
                }
            }
        }
        // Without ship, no item with ship limit can be fit
        if let UItem::Ship(ship) = item {
            let fit_data = self.get_fit_data_mut(ship.get_fit_uid());
            fit_data.refresh_ship_limit_mismatches(u_data, None, None);
        }
    }
}
