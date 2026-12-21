use itertools::Itertools;

use crate::{
    AddMode, Count, DetectedItemKind, Fit, ItemTypeId, MinionState, ModuleRack, ModuleState, PValue, RemoveMode,
    ServiceState, TryMaxCount,
    ad::AItemId,
    rd::RState,
    sol::SolCore,
    svc::vast::ValOptionsInt,
    ud::{UData, UFitId, UItemId, UPhysics},
    val::ValOptions,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Item type a fit stays valid with, and count of items of the type the fit can take.
#[cfg_attr(feature = "serde", derive(refine_serde::VecAsMapEntry))]
#[derive(Copy, Clone)]
pub struct TryItemInfo {
    #[cfg_attr(feature = "serde", vec_map(key))]
    pub type_id: ItemTypeId,
    #[cfg_attr(feature = "serde", vec_map(value))]
    pub count: Count,
}

/// States in which items of tried types are added to a fit.
#[derive(Copy, Clone)]
pub struct TryItemAddStates {
    module_max: ModuleState = ModuleState::Online,
    drone: MinionState = MinionState::InBay,
    fighter: MinionState = MinionState::InBay,
}
const impl Default for TryItemAddStates {
    fn default() -> Self {
        Self { .. }
    }
}
impl TryItemAddStates {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_module_max(mut self, state: ModuleState) -> Self {
        self.module_max = state;
        self
    }
    pub const fn with_drone(mut self, state: MinionState) -> Self {
        self.drone = state;
        self
    }
    pub const fn with_fighter(mut self, state: MinionState) -> Self {
        self.fighter = state;
        self
    }
    pub const fn get_module_max(&self) -> ModuleState {
        self.module_max
    }
    pub const fn get_drone(&self) -> MinionState {
        self.drone
    }
    pub const fn get_fighter(&self) -> MinionState {
        self.fighter
    }
}

impl<'sol> Fit<'sol> {
    /// Returns item types the fit stays valid with, and how many items of each type can be added
    /// one after another, up to the max count. Count equal to the max count means the fit can
    /// take at least that many.
    ///
    /// Implants, boosters and subsystems are not counted, their count is 1 when the fit stays valid
    /// with one. Charges are not counted either: a charge which fits into any module of the fit has
    /// count of 1.
    pub fn try_items(
        &mut self,
        type_ids: &[ItemTypeId],
        max_count: TryMaxCount,
        add_states: TryItemAddStates,
        val_options: &ValOptions,
    ) -> Vec<TryItemInfo> {
        let type_aids = type_ids.iter().map(|v| v.into_aid()).collect_vec();
        let int_val_options = ValOptionsInt::from_pub(val_options, self.sol);
        self.sol.internal_fit_try_items(
            self.uid,
            &type_aids,
            max_count.into_count(),
            add_states,
            &int_val_options,
        )
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private - general
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_fit_try_items(
        &mut self,
        fit_uid: UFitId,
        type_aids: &[AItemId],
        max_count: Count,
        add_states: TryItemAddStates,
        val_options: &ValOptionsInt,
    ) -> Vec<TryItemInfo> {
        let module_max_state = add_states.module_max.into_r_state();
        let mut valid = Vec::new();
        let mut charge_type_aids = Vec::new();
        let mut stance_type_aids = Vec::new();
        // Items added while a type is tried; shared by all the types to allocate once
        let mut added_uids = Vec::new();
        let u_physics = UPhysics::default();
        for type_aid in type_aids {
            let Some(r_item) = self.u_data.get_rd().get_item_by_aid(type_aid) else {
                continue;
            };
            let Some(item_kind) = r_item.base.detected_kind else {
                continue;
            };
            // Skip items which fail static checks
            if !self
                .svc
                .validate_item_static_fast(&self.u_data, fit_uid, &r_item.base, item_kind, val_options)
            {
                continue;
            }
            let count = match item_kind {
                DetectedItemKind::Booster => self.try_item(
                    fit_uid,
                    val_options,
                    Count::ONE,
                    &mut added_uids,
                    |sol| Some(sol.internal_add_booster(fit_uid, *type_aid)),
                    SolCore::internal_remove_booster,
                ),
                DetectedItemKind::Charge => {
                    charge_type_aids.push(*type_aid);
                    continue;
                }
                DetectedItemKind::Drone => self.try_item(
                    fit_uid,
                    val_options,
                    max_count,
                    &mut added_uids,
                    |sol| Some(sol.internal_add_drone(fit_uid, *type_aid, add_states.drone, None, u_physics)),
                    SolCore::internal_remove_drone,
                ),
                DetectedItemKind::Fighter => self.try_item(
                    fit_uid,
                    val_options,
                    max_count,
                    &mut added_uids,
                    |sol| Some(sol.internal_add_fighter(fit_uid, *type_aid, add_states.fighter, u_physics)),
                    SolCore::internal_remove_fighter,
                ),
                DetectedItemKind::Implant => self.try_item(
                    fit_uid,
                    val_options,
                    Count::ONE,
                    &mut added_uids,
                    |sol| Some(sol.internal_add_implant(fit_uid, *type_aid)),
                    SolCore::internal_remove_implant,
                ),
                DetectedItemKind::ModuleHigh => {
                    let state = conv_state(r_item.base.max_state, module_max_state);
                    self.try_item(
                        fit_uid,
                        val_options,
                        max_count,
                        &mut added_uids,
                        |sol| {
                            sol.internal_add_module(
                                fit_uid,
                                ModuleRack::High,
                                AddMode::Equip,
                                *type_aid,
                                state,
                                None,
                                None,
                            )
                            .ok()
                        },
                        |sol, module_uid| sol.internal_remove_module(module_uid, RemoveMode::Free),
                    )
                }
                DetectedItemKind::ModuleMid => {
                    let state = conv_state(r_item.base.max_state, module_max_state);
                    self.try_item(
                        fit_uid,
                        val_options,
                        max_count,
                        &mut added_uids,
                        |sol| {
                            sol.internal_add_module(
                                fit_uid,
                                ModuleRack::Mid,
                                AddMode::Equip,
                                *type_aid,
                                state,
                                None,
                                None,
                            )
                            .ok()
                        },
                        |sol, module_uid| sol.internal_remove_module(module_uid, RemoveMode::Free),
                    )
                }
                DetectedItemKind::ModuleLow => {
                    let state = conv_state(r_item.base.max_state, module_max_state);
                    self.try_item(
                        fit_uid,
                        val_options,
                        max_count,
                        &mut added_uids,
                        |sol| {
                            sol.internal_add_module(
                                fit_uid,
                                ModuleRack::Low,
                                AddMode::Equip,
                                *type_aid,
                                state,
                                None,
                                None,
                            )
                            .ok()
                        },
                        |sol, module_uid| sol.internal_remove_module(module_uid, RemoveMode::Free),
                    )
                }
                DetectedItemKind::Rig => self.try_item(
                    fit_uid,
                    val_options,
                    max_count,
                    &mut added_uids,
                    |sol| sol.internal_add_rig(fit_uid, AddMode::Equip, *type_aid).ok(),
                    |sol, rig_uid| sol.internal_remove_rig(rig_uid, RemoveMode::Free),
                ),
                DetectedItemKind::Service => self.try_item(
                    fit_uid,
                    val_options,
                    max_count,
                    &mut added_uids,
                    |sol| {
                        sol.internal_add_service(fit_uid, AddMode::Equip, *type_aid, ServiceState::Online)
                            .ok()
                    },
                    |sol, service_uid| sol.internal_remove_service(service_uid, RemoveMode::Free),
                ),
                DetectedItemKind::Stance => {
                    stance_type_aids.push(*type_aid);
                    continue;
                }
                DetectedItemKind::Subsystem => self.try_item(
                    fit_uid,
                    val_options,
                    Count::ONE,
                    &mut added_uids,
                    |sol| Some(sol.internal_add_subsystem(fit_uid, *type_aid)),
                    SolCore::internal_remove_subsystem,
                ),
                _ => continue,
            };
            if count > Count::ZERO {
                valid.push(TryItemInfo {
                    type_id: ItemTypeId::from_aid(*type_aid),
                    count,
                });
            }
        }
        if !charge_type_aids.is_empty() {
            self.internal_try_charges(fit_uid, charge_type_aids, val_options, &mut valid);
        }
        if !stance_type_aids.is_empty() {
            self.internal_try_stances(fit_uid, stance_type_aids, val_options, &mut valid);
        }
        valid
    }
    /// Adds items one after another for as long as the fit stays valid, up to the max count, and
    /// removes them all. Returns count of items the fit stayed valid with; an item which can't be
    /// added is not valid.
    ///
    /// Without recording, the items are removed directly instead of through a savepoint and
    /// rollback, which call the same remove method.
    #[inline(always)]
    fn try_item(
        &mut self,
        fit_uid: UFitId,
        val_options: &ValOptionsInt,
        max_count: Count,
        added_uids: &mut Vec<UItemId>,
        add: impl Fn(&mut Self) -> Option<UItemId>,
        remove: impl Fn(&mut Self, UItemId),
    ) -> Count {
        let mut count = Count::ZERO;
        match self.undo.is_recording() {
            true => {
                let savepoint = self.internal_tx_savepoint();
                while count < max_count && add(self).is_some() && self.internal_validate_fit_fast(fit_uid, val_options)
                {
                    count += Count::ONE;
                }
                self.internal_tx_rollback(savepoint);
            }
            false => {
                let item_id_counter = self.u_data.items.get_id_counter();
                while count < max_count
                    && let Some(item_uid) = add(self)
                {
                    added_uids.push(item_uid);
                    if !self.internal_validate_fit_fast(fit_uid, val_options) {
                        break;
                    }
                    count += Count::ONE;
                }
                // Last added item goes first, the way rollback removes them
                while let Some(item_uid) = added_uids.pop() {
                    remove(self, item_uid);
                }
                self.u_data.items.set_id_counter(item_id_counter);
            }
        }
        count
    }
}

fn conv_state(r_state: RState, max_state: RState) -> ModuleState {
    ModuleState::from_r_state(r_state.min(max_state))
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private - charge-specific
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn internal_try_charges(
        &mut self,
        fit_uid: UFitId,
        mut charge_type_aids: Vec<AItemId>,
        val_options: &ValOptionsInt,
        valid: &mut Vec<TryItemInfo>,
    ) {
        for module_uid in get_chargeable_modules(&self.u_data, fit_uid) {
            if charge_type_aids.is_empty() {
                break;
            }
            // Charge loaded into the module stays detached while charges are tried, so tried
            // charges never get its internal ID, and rollback puts it back as it was
            let savepoint = self.internal_tx_savepoint();
            if let Some(old_charge_uid) = self.u_data.items.get(module_uid).get_charge_uid() {
                self.internal_remove_charge(old_charge_uid);
            }
            charge_type_aids.retain(|&charge_type_aid| {
                // Skip charges which fail static checks
                if !self
                    .svc
                    .validate_charge_static_fast(&self.u_data, module_uid, charge_type_aid, val_options)
                {
                    return true;
                }
                let charge_savepoint = self.internal_tx_savepoint();
                self.internal_set_module_charge(module_uid, charge_type_aid);
                let charge_valid = self.internal_validate_fit_fast(fit_uid, val_options);
                self.internal_tx_rollback(charge_savepoint);
                // Charges are not counted, a charge leaves the list with the first module it fits
                if charge_valid {
                    valid.push(TryItemInfo {
                        type_id: ItemTypeId::from_aid(charge_type_aid),
                        count: Count::ONE,
                    });
                }
                !charge_valid
            });
            self.internal_tx_rollback(savepoint);
        }
    }
}

// Every module is tried, even if there is another one with the same type ID, since a charge also
// depends on the state and projections of its module
fn get_chargeable_modules(u_data: &UData, fit_uid: UFitId) -> Vec<UItemId> {
    u_data
        .fits
        .get(fit_uid)
        .iter_module_uids()
        .filter(|&module_uid| match u_data.items.get(module_uid).get_r_item_base() {
            Some(item_rib) => item_rib.capacity > PValue::ZERO && !item_rib.charge_limit.group_ids.is_empty(),
            None => false,
        })
        .collect()
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private - stance-specific
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn internal_try_stances(
        &mut self,
        fit_uid: UFitId,
        stance_type_aids: Vec<AItemId>,
        val_options: &ValOptionsInt,
        valid: &mut Vec<TryItemInfo>,
    ) {
        // Setting a stance removes the one the fit has. The latter stays detached while stances are
        // tried, so tried stances never get its internal ID, and rollback puts it back as it was
        let savepoint = self.internal_tx_savepoint();
        if let Some(old_stance_uid) = self.u_data.fits.get(fit_uid).stance {
            self.internal_remove_stance(old_stance_uid);
        }
        for stance_type_aid in stance_type_aids {
            let stance_savepoint = self.internal_tx_savepoint();
            self.internal_set_fit_stance(fit_uid, stance_type_aid);
            let stance_valid = self.internal_validate_fit_fast(fit_uid, val_options);
            self.internal_tx_rollback(stance_savepoint);
            if stance_valid {
                valid.push(TryItemInfo {
                    type_id: ItemTypeId::from_aid(stance_type_aid),
                    count: Count::ONE,
                });
            }
        }
        self.internal_tx_rollback(savepoint);
    }
}
