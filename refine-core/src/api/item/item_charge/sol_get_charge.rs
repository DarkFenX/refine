use crate::{
    Charge, ItemId, ItemKind, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_charge(&mut self, item_id: &ItemId) -> Result<Charge<'_>, ChargeGetError> {
        let sol = self.inner_mut();
        let charge_uid = sol
            .u_data
            .items
            .get_uid_by_id::<ChargeGetError>(item_id, ItemKind::Charge)?;
        sol.u_data.items.get(charge_uid).dc_charge()?;
        Ok(Charge::new(sol, charge_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ChargeGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotCharge(#[from] ItemKindMatchError),
}
