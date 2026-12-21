use crate::{FullMAttr, UnitInterval};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FullMAttr<'sol> {
    /// Return roll quality for the mutated attribute.
    ///
    /// Almost always returns result, even if roll quality wasn't set by the user for the attribute,
    /// in which case roll is based off base attribute value. None is returned only when user roll
    /// is not set, and there is an error with EVE data (e.g. min mult = max mult for the mutation).
    pub fn get_roll(&self) -> Option<UnitInterval> {
        let attr_aid = &self.attr_aid;
        let u_item = self.sol.u_data.items.get(self.item_uid);
        if let Some(&roll) = u_item.get_mutation_data().unwrap().get_attr_rolls().get(attr_aid) {
            return Some(roll);
        }
        // If roll data was not available, calculate it using unmutated attribute value
        let attr_rid = self.sol.u_data.get_rd().get_attr_rid_by_aid(attr_aid).unwrap();
        let a_mutation_range = u_item
            .get_mutation_data()
            .unwrap()
            .get_cache()
            .unwrap()
            .get_r_mutator()
            .attr_mods
            .get(&attr_rid)
            .unwrap();
        // In absence of mutation, for purposes of calculating roll, it is fine to use base
        // attribute value in place of unmutated attribute value:
        // - in case mutation range includes multiplier of 1, it means base value won't be shifted,
        //   an in absence of mutation - base value matches unmutated value;
        // - if value was shifted into any direction (e.g. unmutated 10 with range [1.2, 1.4]
        //   exposed as base value 12), it will still lie on appropriate edge of shifted roll (in
        //   this case it will be 0.0 relatively [14.4, 16.8] range - range is wrong, result is
        //   right).
        let value = *u_item.get_r_item_flex_data().unwrap().attrs.get(&attr_rid).unwrap();
        a_mutation_range.resolve_absolute_into_roll(value, value)
    }
}
