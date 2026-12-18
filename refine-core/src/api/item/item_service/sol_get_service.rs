use crate::{
    ItemId, ItemKind, Service, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_service(&mut self, item_id: &ItemId) -> Result<Service<'_>, ServiceGetError> {
        let sol = self.inner_mut();
        let service_uid = sol
            .u_data
            .items
            .get_uid_by_id::<ServiceGetError>(item_id, ItemKind::Service)?;
        sol.u_data.items.get(service_uid).dc_service()?;
        Ok(Service::new(sol, service_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ServiceGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotService(#[from] ItemKindMatchError),
}
