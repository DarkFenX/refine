use crate::{AttrId, ItemAttrValues, err::basic::ItemLoadedError, rd::RAttrId, sol::SolCore, ud::USkillKey};

impl SolCore {
    pub(in crate::api) fn internal_get_skill_attr(
        &self,
        skill_key: USkillKey,
        attr_rid: RAttrId,
    ) -> Result<ItemAttrValues, ItemLoadedError> {
        let skill_view = self.util_get_skill_view(skill_key)?;
        let calc_vals = skill_view.make_attr_calc().get_vals(attr_rid);
        Ok(ItemAttrValues::from_calc_attr_vals(calc_vals))
    }
    pub(in crate::api) fn internal_get_skill_attrs(
        &self,
        skill_key: USkillKey,
    ) -> Result<Vec<(AttrId, ItemAttrValues)>, ItemLoadedError> {
        let skill_view = self.util_get_skill_view(skill_key)?;
        let attr_calc = skill_view.make_attr_calc();
        let attrs = attr_calc
            .iter_attr_rids()
            .map(|attr_rid| {
                (
                    AttrId::from_aid(self.u_data.r_data.get_attr_by_rid(attr_rid).aid),
                    ItemAttrValues::from_calc_attr_vals(attr_calc.get_vals(attr_rid)),
                )
            })
            .collect();
        Ok(attrs)
    }
}
