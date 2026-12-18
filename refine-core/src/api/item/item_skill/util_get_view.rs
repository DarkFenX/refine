use crate::{err::basic::ItemLoadedError, sol::SolCore, svc::calc::SkillView, ud::USkillKey};

impl SolCore {
    pub(in crate::api::item::item_skill) fn util_get_skill_view(
        &self,
        skill_key: USkillKey,
    ) -> Result<SkillView<'_>, ItemLoadedError> {
        match SkillView::try_make(&self.u_data, skill_key) {
            Some(skill_view) => Ok(skill_view),
            None => Err(ItemLoadedError {
                item_id: self.internal_get_skill_item_id(skill_key),
            }),
        }
    }
}
