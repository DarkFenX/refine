use crate::{
    AddMode, CmdResps, EffectId, EffectMode, FitId, FitIdBr, ItemId, ItemIdBr, ItemTypeId, ModuleRack, ModuleState,
    OptionalReload, Spool,
    ctl::{AddMutation, AddedItemIdsResp, core::shared::EffectModes},
    err::BrResolveError,
};

// Core commands
pub type ModuleAddCmd = ModuleAddCmdGen<ItemId>;
pub type ModuleAddCmdBr = ModuleAddCmdGen<ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct ModuleAddCmdGen<I> {
    rack: ModuleRack,
    add_mode: AddMode,
    type_id: ItemTypeId,
    state: ModuleState,
    mutation: Option<AddMutation> = None,
    charge_type_id: Option<ItemTypeId> = None,
    spool_override: Option<Spool> = None,
    optional_reload_override: Option<OptionalReload> = None,
    #[cfg_attr(feature = "serde", serde(default))]
    proj_item_ids: Vec<I> = Vec::new(),
    #[cfg_attr(feature = "serde", serde(default))]
    effect_modes: EffectModes = EffectModes::new(),
}

// Extra context commands
pub type ModuleAddCmdCtxFit = ModuleAddCmdCtxFitGen<FitId, ItemId>;
pub type ModuleAddCmdCtxFitBr = ModuleAddCmdCtxFitGen<FitIdBr, ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "F: serde::Deserialize<'de>, I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct ModuleAddCmdCtxFitGen<F, I> {
    fit_id: F,
    #[cfg_attr(feature = "serde", serde(flatten))]
    core: ModuleAddCmdGen<I>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> ModuleAddCmdGen<I> {
    pub const fn new(rack: ModuleRack, add_mode: AddMode, type_id: ItemTypeId, state: ModuleState) -> Self {
        Self {
            rack,
            add_mode,
            type_id,
            state,
            ..
        }
    }
    pub const fn with_mutation(mut self, mutation: AddMutation) -> Self {
        self.mutation = Some(mutation);
        self
    }
    pub const fn with_charge_type_id(mut self, charge_type_id: ItemTypeId) -> Self {
        self.charge_type_id = Some(charge_type_id);
        self
    }
    pub const fn with_spool_override(mut self, spool_override: Spool) -> Self {
        self.spool_override = Some(spool_override);
        self
    }
    pub const fn with_optional_reload_override(mut self, optional_reload_override: OptionalReload) -> Self {
        self.optional_reload_override = Some(optional_reload_override);
        self
    }
    pub fn with_proj_item_ids(mut self, proj_item_ids: impl IntoIterator<Item = I>) -> Self {
        self.proj_item_ids.extend(proj_item_ids);
        self
    }
    pub fn with_effect_modes(mut self, effect_modes: impl IntoIterator<Item = (EffectId, EffectMode)>) -> Self {
        self.effect_modes.extend(effect_modes);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ModuleAddCmd {
    pub(in crate::ctl) const fn into_ctx_fit(self, fit_id: FitId) -> ModuleAddCmdCtxFit {
        ModuleAddCmdCtxFit { fit_id, core: self }
    }
}
impl ModuleAddCmdBr {
    pub(in crate::ctl) const fn into_ctx_fit_br(self, fit_id: impl [const] Into<FitIdBr>) -> ModuleAddCmdCtxFitBr {
        ModuleAddCmdCtxFitBr {
            fit_id: fit_id.into(),
            core: self,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ModuleAddCmdBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<ModuleAddCmd, BrResolveError> {
        Ok(ModuleAddCmd {
            proj_item_ids: resps.resolve_item_ids(self.proj_item_ids)?,
            rack: self.rack,
            add_mode: self.add_mode,
            type_id: self.type_id,
            state: self.state,
            mutation: self.mutation,
            charge_type_id: self.charge_type_id,
            spool_override: self.spool_override,
            optional_reload_override: self.optional_reload_override,
            effect_modes: self.effect_modes,
        })
    }
}

impl ModuleAddCmdCtxFitBr {
    pub(in crate::ctl) fn br_resolve(self, resps: &CmdResps) -> Result<ModuleAddCmdCtxFit, BrResolveError> {
        Ok(ModuleAddCmdCtxFit {
            fit_id: resps.resolve_fit_id(self.fit_id)?,
            core: self.core.br_resolve(resps)?,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl ModuleAddCmd {
    pub(in crate::ctl) fn execute(self, core_fit: &mut rc::Fit) -> Result<AddedItemIdsResp, ModuleAddError> {
        let Self {
            rack,
            add_mode,
            type_id,
            state,
            mutation,
            charge_type_id,
            spool_override,
            optional_reload_override,
            proj_item_ids,
            effect_modes,
        } = self;
        let mut core_module = core_fit.add_module(rack, add_mode, type_id, state)?;
        if let Some(mutation) = mutation.as_ref() {
            let mut core_mutation = core_module.mutate(mutation.mutator_id).unwrap();
            mutation.apply_attrs(&mut core_mutation);
        }
        if let Some(charge_type_id) = charge_type_id {
            core_module.set_charge_type_id(charge_type_id);
        }
        if let Some(spool_override) = spool_override {
            core_module.set_spool_override(Some(spool_override));
        }
        if let Some(optional_reload_override) = optional_reload_override {
            core_module.set_optional_reload_override(Some(optional_reload_override));
        }
        effect_modes.apply(&mut core_module);
        for projectee_item_id in proj_item_ids.iter() {
            match core_module.add_proj(projectee_item_id) {
                Ok(..) => (),
                // Silently accept failure due to existing projection
                Err(crate::err::core::ProjAddError::ProjectionAlreadyExists(..)) => (),
                Err(err) => return Err(err.into()),
            }
        }
        Ok(AddedItemIdsResp::from_core_module(core_module))
    }
}
#[derive(thiserror::Error, Debug)]
pub enum ModuleAddError {
    #[error(transparent)]
    ModuleAdd(#[from] crate::err::core::ModuleAddError),
    #[error("failed to add projection")]
    ProjAdd(#[from] crate::err::core::ProjAddError),
}

impl ModuleAddCmdCtxFit {
    pub(in crate::ctl) fn execute(self, core_sol: &mut rc::Sol) -> Result<AddedItemIdsResp, FitGetModuleAddError> {
        let mut core_fit = core_sol.get_fit(&self.fit_id)?;
        Ok(self.core.execute(&mut core_fit)?)
    }
}
#[derive(thiserror::Error, Debug)]
pub enum FitGetModuleAddError {
    #[error(transparent)]
    FitGet(#[from] crate::err::core::FitGetError),
    #[error(transparent)]
    ModuleAdd(crate::err::core::ModuleAddError),
    #[error("failed to add projection")]
    ProjAdd(#[source] crate::err::core::ProjAddError),
}
impl From<ModuleAddError> for FitGetModuleAddError {
    fn from(err: ModuleAddError) -> Self {
        match err {
            ModuleAddError::ModuleAdd(inner) => Self::ModuleAdd(inner),
            ModuleAddError::ProjAdd(inner) => Self::ProjAdd(inner),
        }
    }
}
