use crate::{
    rd::RState,
    sol::SolCore,
    svc::Svc,
    ud::{UData, UEffectUpdates, UItem, UItemId, ULoadedItemView},
};

impl SolCore {
    pub(in crate::api) fn util_switch_item_state(
        u_data: &mut UData,
        svc: &mut Svc,
        item_uid: UItemId,
        old_state: RState,
        new_state: RState,
        eupdates: &UEffectUpdates,
    ) {
        if new_state != old_state {
            let u_item = u_data.items.get(item_uid);
            SolCore::util_internal_switch_item_state(u_data, svc, item_uid, u_item, old_state, new_state, eupdates);
        }
        SolCore::util_internal_remove_stopped_reffs(u_data, item_uid, eupdates);
    }
    pub(in crate::api::util) fn util_internal_switch_item_state(
        u_data: &UData,
        svc: &mut Svc,
        item_uid: UItemId,
        u_item: &UItem,
        old_state: RState,
        new_state: RState,
        eupdates: &UEffectUpdates,
    ) {
        // Doesn't remove stopped effects from running effects
        switch_item_state(svc, item_uid, u_item, old_state, new_state);
        SolCore::util_internal_process_effect_updates(u_data, svc, item_uid, u_item, eupdates);
    }
}

fn switch_item_state(svc: &mut Svc, item_uid: UItemId, u_item: &UItem, old_state: RState, new_state: RState) {
    match new_state.cmp(&old_state) {
        std::cmp::Ordering::Equal => (),
        std::cmp::Ordering::Greater => {
            let loaded = ULoadedItemView::try_make(u_item);
            for &state in RState::above_up_to(old_state, new_state) {
                svc.notify_state_activated(item_uid, u_item, state);
                if let Some(loaded) = loaded {
                    svc.notify_item_state_activated_loaded(item_uid, loaded, state);
                }
            }
        }
        std::cmp::Ordering::Less => {
            let loaded = ULoadedItemView::try_make(u_item);
            for &state in RState::above_up_to(new_state, old_state).iter().rev() {
                if let Some(loaded) = loaded {
                    svc.notify_item_state_deactivated_loaded(item_uid, loaded, state);
                }
                svc.notify_state_deactivated(item_uid, u_item, state);
            }
        }
    }
}
