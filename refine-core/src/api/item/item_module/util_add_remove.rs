use crate::{
    sol::SolCore,
    svc::Svc,
    ud::{UData, UEffectUpdates, UItemId},
};

impl SolCore {
    /// Adds a module to services. It has no charge at this point.
    pub(super) fn util_add_module(
        u_data: &mut UData,
        svc: &mut Svc,
        module_uid: UItemId,
        reuse_eupdates: &mut UEffectUpdates,
    ) {
        let u_item = u_data.items.get_mut(module_uid);
        u_item.update_reffs(reuse_eupdates, u_data.src.get_rd());
        SolCore::util_add_item(u_data, svc, module_uid, reuse_eupdates);
    }
    /// Removes a module from services. Its charge has to be removed before.
    pub(super) fn util_remove_module(
        u_data: &mut UData,
        svc: &mut Svc,
        module_uid: UItemId,
        reuse_eupdates: &mut UEffectUpdates,
    ) {
        let u_item = u_data.items.get_mut(module_uid);
        u_item.stop_all_reffs(reuse_eupdates, u_data.src.get_rd());
        SolCore::util_remove_item(u_data, svc, module_uid, reuse_eupdates);
    }
    /// Removes a module and its charge from services, returning the charge. They stay in user data.
    pub(super) fn util_detach_module_with_charge(
        u_data: &mut UData,
        svc: &mut Svc,
        module_uid: UItemId,
        reuse_eupdates: &mut UEffectUpdates,
    ) -> Option<UItemId> {
        let charge_uid = u_data.items.get(module_uid).dc_module().unwrap().get_charge_uid();
        if let Some(charge_uid) = charge_uid {
            SolCore::util_remove_charge(u_data, svc, charge_uid, reuse_eupdates);
        }
        SolCore::util_remove_module(u_data, svc, module_uid, reuse_eupdates);
        charge_uid
    }
    /// Adds a module and a charge detached from it to services.
    pub(super) fn util_reattach_module_with_charge(
        u_data: &mut UData,
        svc: &mut Svc,
        module_uid: UItemId,
        charge_uid: Option<UItemId>,
        reuse_eupdates: &mut UEffectUpdates,
    ) {
        SolCore::util_add_module(u_data, svc, module_uid, reuse_eupdates);
        if let Some(charge_uid) = charge_uid {
            // Activation of the charge is defined by module effects which have just been started
            let u_charge = u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
            u_charge.set_activated(reuse_eupdates.charge.unwrap_or(false));
            SolCore::util_add_charge(u_data, svc, charge_uid, reuse_eupdates);
        }
    }
}
