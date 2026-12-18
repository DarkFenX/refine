use crate::{
    Character, ItemId, ItemKind, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_character(&mut self, item_id: &ItemId) -> Result<Character<'_>, CharacterGetError> {
        let sol = self.inner_mut();
        let character_uid = sol
            .u_data
            .items
            .get_uid_by_id::<CharacterGetError>(item_id, ItemKind::Character)?;
        sol.u_data.items.get(character_uid).dc_character()?;
        Ok(Character::new(sol, character_uid))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CharacterGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotCharacter(#[from] ItemKindMatchError),
}
