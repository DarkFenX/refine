use super::shared::get_fit_rack_mut;
use crate::{
    AddMode, Fit, ItemTypeId, Module, ModuleRack, ModuleState, RemoveMode,
    ad::AItemId,
    api::item::shared::{add_to_ordered, get_ordered_add_pos, get_ordered_add_undo_mode, return_to_ordered},
    err::basic::ModulePosLimitError,
    sol::{SolCore, UndoStep},
    ud::{UCharge, UFitId, UItem, UItemId, UItemMutationRequest, UModule},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn add_module(
        &mut self,
        rack: ModuleRack,
        pos_mode: AddMode,
        type_id: ItemTypeId,
        state: ModuleState,
    ) -> Result<Module<'_>, ModuleAddError> {
        let module_uid =
            self.sol
                .internal_add_module(self.uid, rack, pos_mode, type_id.into_aid(), state, None, None)?;
        Ok(Module::new(self.sol, module_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ModuleAddError {
    #[error(transparent)]
    ModulePosLimit(#[from] ModulePosLimitError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_add_module(
        &mut self,
        fit_uid: UFitId,
        rack: ModuleRack,
        pos_mode: AddMode,
        type_aid: AItemId,
        state: ModuleState,
        mutation: Option<UItemMutationRequest>,
        charge_type_aid: Option<AItemId>,
    ) -> Result<UItemId, ModulePosLimitError> {
        let u_fit_rack = get_fit_rack_mut(&mut self.u_data.fits, fit_uid, rack);
        // Calculate position for the module before changing anything, since the module or modules
        // it shifts might need a position past the last one
        let Some(pos) = get_ordered_add_pos(u_fit_rack, pos_mode) else {
            return Err(ModulePosLimitError {
                fit_id: self.u_data.fits.get_ext_id_by_int_id(fit_uid),
                rack,
            });
        };
        let module_item_id = self.u_data.items.alloc_id();
        let u_module = UModule::new(
            module_item_id,
            type_aid,
            fit_uid,
            state,
            rack,
            pos,
            mutation,
            None,
            self.u_data.src.get_rd(),
        );
        let module_u_item = UItem::Module(u_module);
        let module_uid = self.u_data.items.add(module_u_item);
        // Check if there is a module on position we want to have module, and if yes, remove it
        // before adding new one
        if let AddMode::Replace(..) = pos_mode
            && let Some(old_module_uid) = u_fit_rack.get(pos)
        {
            self.internal_remove_module(old_module_uid, RemoveMode::Free);
        }
        // Update part of user data (fit rack and modules from it)
        let u_fit_rack = get_fit_rack_mut(&mut self.u_data.fits, fit_uid, rack);
        add_to_ordered(u_fit_rack, &mut self.u_data.items, module_uid, pos, pos_mode);
        // Create and add charge
        let charge_uid = match charge_type_aid {
            Some(charge_type_aid) => {
                let charge_item_id = self.u_data.items.alloc_id();
                // Update user data with new charge info
                let u_charge = UCharge::new(
                    charge_item_id,
                    charge_type_aid,
                    fit_uid,
                    module_uid,
                    false,
                    false,
                    self.u_data.get_rd(),
                );
                let charge_u_item = UItem::Charge(u_charge);
                let charge_uid = self.u_data.items.add(charge_u_item);
                Some(charge_uid)
            }
            None => None,
        };
        // Update on-module data regarding charge
        let u_module = self.u_data.items.get_mut(module_uid).dc_module_mut().unwrap();
        u_module.set_charge_uid(charge_uid);
        self.attach_module(module_uid, charge_uid);
        if self.undo.is_recording() {
            self.undo
                .record(UndoStep::ModuleAdded(module_uid, get_ordered_add_undo_mode(pos_mode)));
        }
        Ok(module_uid)
    }
    pub(in crate::api) fn internal_reattach_module(&mut self, module_uid: UItemId, pos_mode: RemoveMode) {
        self.u_data.items.reattach(module_uid);
        let u_module = self.u_data.items.get(module_uid).dc_module().unwrap();
        let fit_uid = u_module.get_fit_uid();
        let rack = u_module.get_rack();
        let pos = u_module.get_pos();
        let charge_uid = u_module.get_charge_uid();
        let has_projs = !u_module.get_projs().is_empty();
        if let Some(charge_uid) = charge_uid {
            self.u_data.items.reattach(charge_uid);
        }
        // Put module back to the position it was removed from
        let u_fit_rack = get_fit_rack_mut(&mut self.u_data.fits, fit_uid, rack);
        return_to_ordered(u_fit_rack, &mut self.u_data.items, module_uid, pos, pos_mode);
        self.attach_module(module_uid, charge_uid);
        // Only reattached modules and charges can have projections. Charge projects whatever its
        // module projects
        if has_projs {
            SolCore::util_reg_item_projs(&self.u_data, &mut self.svc, &mut self.rev_projs, module_uid);
            if let Some(charge_uid) = charge_uid {
                SolCore::util_reg_item_projs(&self.u_data, &mut self.svc, &mut self.rev_projs, charge_uid);
            }
        }
    }
    fn attach_module(&mut self, module_uid: UItemId, charge_uid: Option<UItemId>) {
        // Add module to services. While adding module, effect updates structure records if charge
        // needs to be activated
        SolCore::util_add_module(&mut self.u_data, &mut self.svc, module_uid, &mut self.reuse.eupdates);
        if let Some(charge_uid) = charge_uid {
            if self.reuse.eupdates.charge.unwrap_or(false) {
                let u_charge = self.u_data.items.get_mut(charge_uid).dc_charge_mut().unwrap();
                u_charge.set_activated(true);
            }
            SolCore::util_add_charge(&mut self.u_data, &mut self.svc, charge_uid, &mut self.reuse.eupdates);
        }
    }
}
