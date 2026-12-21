use crate::{AttrId, Modification, err::basic::ItemLoadedError, rd::RAttrId, sol::SolCore, ud::USkillKey};

impl SolCore {
    pub(in crate::api) fn internal_get_skill_attr_modifiers(
        &self,
        skill_key: USkillKey,
        attr_rid: RAttrId,
    ) -> Result<Vec<Modification>, ItemLoadedError> {
        let skill_view = self.util_get_skill_view(skill_key)?;
        let item_id = skill_view.fit_skill.item_id;
        Ok(skill_view.make_attr_calc().get_mods(attr_rid, item_id))
    }
    pub(in crate::api) fn internal_get_skill_all_modifiers(
        &self,
        skill_key: USkillKey,
    ) -> Result<Vec<(AttrId, Vec<Modification>)>, ItemLoadedError> {
        let skill_view = self.util_get_skill_view(skill_key)?;
        let item_id = skill_view.fit_skill.item_id;
        let attr_calc = skill_view.make_attr_calc();
        let all_mods = attr_calc
            .iter_attr_rids()
            .filter_map(|attr_rid| {
                let mods = attr_calc.get_mods(attr_rid, item_id);
                match mods.is_empty() {
                    true => None,
                    false => Some((
                        AttrId::from_aid(self.u_data.get_rd().get_attr_by_rid(attr_rid).aid),
                        mods,
                    )),
                }
            })
            .collect();
        Ok(all_mods)
    }
}
