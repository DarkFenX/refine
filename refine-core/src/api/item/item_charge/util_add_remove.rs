use crate::{
    sol::SolCore,
    svc::Svc,
    ud::{UData, UEffectUpdates, UItemId},
};

impl SolCore {
    /// Links a charge to its module, and adds it to services.
    pub(in crate::api) fn util_add_charge(
        u_data: &mut UData,
        svc: &mut Svc,
        charge_uid: UItemId,
        reuse_eupdates: &mut UEffectUpdates,
    ) {
        let u_charge = u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
        u_charge.update_reffs(reuse_eupdates, u_data.src.get_rd());
        let module_uid = u_charge.get_cont_item_uid();
        let u_module = u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        u_module.set_charge_uid(Some(charge_uid));
        SolCore::util_add_item(u_data, svc, charge_uid, reuse_eupdates);
    }
    /// Unlinks a charge from its module, and removes it from services.
    pub(in crate::api) fn util_remove_charge(
        u_data: &mut UData,
        svc: &mut Svc,
        charge_uid: UItemId,
        reuse_eupdates: &mut UEffectUpdates,
    ) {
        let u_charge = u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
        u_charge.stop_all_reffs(reuse_eupdates, u_data.src.get_rd());
        let module_uid = u_charge.get_cont_item_uid();
        let u_module = u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        u_module.set_charge_uid(None);
        SolCore::util_remove_item(u_data, svc, charge_uid, reuse_eupdates);
    }
}
