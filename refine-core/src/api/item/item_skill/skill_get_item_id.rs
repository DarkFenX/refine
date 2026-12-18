use crate::{ItemId, sol::SolCore, ud::USkillKey};

impl SolCore {
    pub(in crate::api) fn internal_get_skill_item_id(&self, skill_key: USkillKey) -> ItemId {
        self.u_data.get_fit_skill(skill_key).item_id
    }
}
