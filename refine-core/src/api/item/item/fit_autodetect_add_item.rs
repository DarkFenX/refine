use crate::{
    AddMode, DetectedItemKind, Fit, Item, ItemTypeId, MinionState, ModuleRack, ModuleState, ServiceState,
    ad::AItemId,
    err::basic::{ModulePosLimitError, RigPosLimitError, ServicePosLimitError},
    rd::RState,
    sol::SolCore,
    ud::{UFitId, UItemId, UPhysics, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn autodetect_add_item(&mut self, type_id: ItemTypeId) -> Result<Item<'_>, FitItemAutodetectAddError> {
        let item_uid = self
            .sol
            .internal_fit_autodetect_add_item(self.uid, type_id.into_aid())?;
        Ok(Item::new(self.sol, UUnifiedItemKey::Item(item_uid)))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum FitItemAutodetectAddError {
    #[error("type ID {0} not found")]
    TypeId(ItemTypeId),
    #[error("item kind could not be detected")]
    KindUnknown,
    #[error("item of kind \"{0}\" cannot be auto-added to the fit")]
    KindInvalid(DetectedItemKind),
    #[error(transparent)]
    ModulePosLimit(#[from] ModulePosLimitError),
    #[error(transparent)]
    RigPosLimit(#[from] RigPosLimitError),
    #[error(transparent)]
    ServicePosLimit(#[from] ServicePosLimitError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    pub(in crate::api) fn internal_fit_autodetect_add_item(
        &mut self,
        fit_uid: UFitId,
        type_aid: AItemId,
    ) -> Result<UItemId, FitItemAutodetectAddError> {
        let Some(r_item) = self.u_data.get_rd().get_item_by_aid(&type_aid) else {
            return Err(FitItemAutodetectAddError::TypeId(ItemTypeId::from_aid(type_aid)));
        };
        let Some(item_kind) = r_item.base.detected_kind else {
            return Err(FitItemAutodetectAddError::KindUnknown);
        };
        let item_uid = match item_kind {
            DetectedItemKind::Booster => self.internal_add_booster(fit_uid, type_aid),
            DetectedItemKind::Drone => {
                self.internal_add_drone(fit_uid, type_aid, MinionState::Engaging, None, UPhysics::default())
            }
            DetectedItemKind::Fighter => {
                self.internal_add_fighter(fit_uid, type_aid, MinionState::Engaging, UPhysics::default())
            }
            DetectedItemKind::Implant => self.internal_add_implant(fit_uid, type_aid),
            DetectedItemKind::ModuleHigh => self.internal_add_module(
                fit_uid,
                ModuleRack::High,
                AddMode::Equip,
                type_aid,
                conv_state(r_item.base.max_state),
                None,
                None,
            )?,
            DetectedItemKind::ModuleMid => self.internal_add_module(
                fit_uid,
                ModuleRack::Mid,
                AddMode::Equip,
                type_aid,
                conv_state(r_item.base.max_state),
                None,
                None,
            )?,
            DetectedItemKind::ModuleLow => self.internal_add_module(
                fit_uid,
                ModuleRack::Low,
                AddMode::Equip,
                type_aid,
                conv_state(r_item.base.max_state),
                None,
                None,
            )?,
            DetectedItemKind::Rig => self.internal_add_rig(fit_uid, AddMode::Equip, type_aid)?,
            DetectedItemKind::Service => {
                self.internal_add_service(fit_uid, AddMode::Equip, type_aid, ServiceState::Online)?
            }
            DetectedItemKind::Stance => self.internal_set_fit_stance(fit_uid, type_aid),
            DetectedItemKind::Subsystem => self.internal_add_subsystem(fit_uid, type_aid),
            kind => return Err(FitItemAutodetectAddError::KindInvalid(kind)),
        };
        Ok(item_uid)
    }
}

fn conv_state(r_state: RState) -> ModuleState {
    match r_state {
        RState::Ghost => ModuleState::Disabled,
        RState::Disabled => ModuleState::Disabled,
        RState::Offline => ModuleState::Offline,
        RState::Online => ModuleState::Online,
        RState::Active => ModuleState::Active,
        RState::Overload => ModuleState::Active,
    }
}
