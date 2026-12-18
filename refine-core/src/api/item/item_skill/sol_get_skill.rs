use crate::{
    ItemId, ItemKind, Skill, Sol,
    err::{ItemKindMatchError, basic::ItemFoundError},
    ud::UUnifiedItemKey,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl Sol {
    pub fn get_skill(&mut self, item_id: &ItemId) -> Result<Skill<'_>, SkillGetError> {
        let sol = self.inner_mut();
        match sol.u_data.items.get_ukey_by_id_err(item_id)? {
            UUnifiedItemKey::Skill(skill_key) => Ok(Skill::new(sol, skill_key)),
            UUnifiedItemKey::Item(item_uid) => Err(ItemKindMatchError {
                item_id: *item_id,
                expected_kind: ItemKind::Skill,
                actual_kind: sol.u_data.items.get(item_uid).get_item_kind(),
            }
            .into()),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SkillGetError {
    #[error(transparent)]
    ItemNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ItemIsNotSkill(#[from] ItemKindMatchError),
}
