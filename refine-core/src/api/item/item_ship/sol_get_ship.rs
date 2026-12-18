use crate::{
    ItemId, ItemKind, Ship, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_ship(&mut self, item_id: &ItemId) -> Result<Ship<'_>, ShipGetError> {
        let sol = self.inner_mut();
        let ship_uid = sol
            .u_data
            .items
            .get_uid_by_id::<ShipGetError>(item_id, ItemKind::Ship)?;
        sol.u_data.items.get(ship_uid).dc_ship()?;
        Ok(Ship::new(sol, ship_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ShipGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotShip(#[from] ItemKindMatchError),
}
