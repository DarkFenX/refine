use crate::{
    ItemId, ItemKind, Module, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_module(&mut self, item_id: &ItemId) -> Result<Module<'_>, ModuleGetError> {
        let sol = self.inner_mut();
        let module_uid = sol
            .u_data
            .items
            .get_uid_by_id::<ModuleGetError>(item_id, ItemKind::Module)?;
        sol.u_data.items.get(module_uid).dc_module()?;
        Ok(Module::new(sol, module_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ModuleGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotModule(#[from] ItemKindMatchError),
}
