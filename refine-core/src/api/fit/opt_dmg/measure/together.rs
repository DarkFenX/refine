use super::{
    OptDmgInputs,
    groups::{TypeContext, TypeGroup},
    inputs::{is_changed, is_raised},
    relations::OptDmgRelations,
};
use crate::{
    PValue,
    api::fit::opt_dmg::support::OptDmgStat,
    sol::SolCore,
    ud::{UFitId, UItemId},
};

/// Two items of every group which are fitted together, since a type can change itself as well.
pub(super) struct Together<'a> {
    sol: &'a mut SolCore,
    fit_uid: UFitId,
    inputs: &'a OptDmgInputs,
    groups: &'a [TypeGroup],
    // [group]
    item_uids: Vec<Vec<UItemId>>,
}
impl<'a> Together<'a> {
    pub(super) fn new(
        sol: &'a mut SolCore,
        fit_uid: UFitId,
        inputs: &'a OptDmgInputs,
        groups: &'a [TypeGroup],
    ) -> Self {
        Self {
            sol,
            fit_uid,
            inputs,
            groups,
            item_uids: vec![Vec::with_capacity(2); groups.len()],
        }
    }
    /// Returns false if there is no place for all of them.
    pub(super) fn add_all(&mut self) -> bool {
        (0..self.groups.len()).all(|index| self.add(index))
    }
    /// Add only rigs or only modules. Returns false if there is no place for all of them.
    pub(super) fn add_kind(&mut self, is_rig: bool) -> bool {
        (0..self.groups.len())
            .filter(|&index| self.inputs.types[self.groups[index].get_example()].is_rig == is_rig)
            .all(|index| self.add(index))
    }
    pub(super) fn remove_all(&mut self) {
        for index in 0..self.groups.len() {
            self.remove(index);
        }
    }
    /// Fits a type next to everything else for a moment. Returns nothing if there is no place for
    /// it.
    pub(super) fn get_context(&mut self, type_index: usize) -> Option<TypeContext> {
        let item_uid = self.add_item(type_index)?;
        let attrs = &self.inputs.types[type_index].attrs;
        let are_attrs_active = attrs
            .iter()
            .map(|attr| attr.is_active(self.sol.get_opt_dmg_attr_value(item_uid, attr.attr_rid)))
            .collect();
        // Effects of the weakest items can be hidden by stacking penalties, that is why modifiers
        // are used instead of values
        let affector_uids = self
            .sol
            .get_opt_dmg_affectors(item_uid, attrs.iter().map(|attr| attr.attr_rid));
        let use_affector_uids = self.sol.get_opt_dmg_use_affectors(item_uid);
        let count_limit_affector_uids = match self.inputs.types[type_index].is_limited {
            true => self.sol.get_opt_dmg_count_limit_affectors(item_uid),
            false => Vec::new(),
        };
        self.sol.remove_opt_dmg_item(item_uid);
        Some(TypeContext {
            are_attrs_active,
            changers: self.find_groups(&affector_uids),
            use_changers: self.find_groups(&use_affector_uids),
            count_limit_changers: self.find_groups(&count_limit_affector_uids),
        })
    }
    fn find_groups(&self, item_uids: &[UItemId]) -> Vec<usize> {
        (0..self.groups.len())
            .filter(|&index| self.item_uids[index].iter().any(|uid| item_uids.contains(uid)))
            .collect()
    }
    /// Checks if a type of the first group raises damage when there is one of the second group.
    /// Nothing else should be fitted.
    pub(super) fn is_pair_raising_damage(&mut self, stat: &OptDmgStat, index: usize, other_index: usize) -> bool {
        let [example, other_example] = [index, other_index].map(|index| self.groups[index].get_example());
        let Some(other_uid) = self.add_item(other_example) else {
            return false;
        };
        let dps = self.get_dps(stat);
        let mut is_raising = false;
        if let Some(item_uid) = self.add_item(example) {
            is_raising = is_raised(dps, self.get_dps(stat));
            self.sol.remove_opt_dmg_item(item_uid);
        }
        self.sol.remove_opt_dmg_item(other_uid);
        is_raising
    }
    /// Checks if a type can make types of a group take less CPU or powergrid. Nothing else should
    /// be fitted.
    pub(super) fn can_lower_use(&mut self, type_index: usize, group: &TypeGroup) -> bool {
        // If something changes its values, or if it replaces use with its own value, then what it
        // does depends on what else is fitted
        let is_changed = (self.groups.iter()).any(|v| v.types.contains(&type_index) && !v.changers.is_empty());
        let is_replacing = (self.inputs.types[type_index].attrs.iter()).any(|attr| attr.neutral.is_none());
        if is_changed || is_replacing {
            return true;
        }
        let Some(other_uid) = self.add_item(group.get_example()) else {
            return true;
        };
        let mut can_lower = true;
        let old_use = self.sol.get_opt_dmg_use_values(other_uid);
        if let Some(item_uid) = self.add_item(type_index) {
            let new_use = self.sol.get_opt_dmg_use_values(other_uid);
            can_lower = old_use.iter().zip(&new_use).any(|(&(attr_rid, old), &(_, new))| {
                // If it changes use but the value is the same, it can be different for other types
                let mut get_affectors = || self.sol.get_opt_dmg_affectors(other_uid, std::iter::once(attr_rid));
                new < old || new == old && get_affectors().contains(&item_uid)
            });
            self.sol.remove_opt_dmg_item(item_uid);
        }
        self.sol.remove_opt_dmg_item(other_uid);
        can_lower
    }
    /// Get groups which raise damage, but it was not known yet.
    pub(super) fn find_damage_raises(
        &mut self,
        stat: &OptDmgStat,
        relations: &[OptDmgRelations],
    ) -> Vec<&'a TypeGroup> {
        let mut idle: Vec<usize> = (0..self.groups.len())
            .filter(|&index| {
                let example = self.groups[index].get_example();
                !self.item_uids[index].is_empty()
                    && !self.inputs.types[example].raises_damage_alone
                    && !relations[example].raises_damage
            })
            .collect();
        let dps = self.get_dps(stat);
        // In most cases none of them does, so check them all at once first
        for &index in idle.iter() {
            self.remove(index);
        }
        let is_any = is_changed(dps, self.get_dps(stat));
        for &index in idle.iter() {
            self.add(index);
        }
        if !is_any {
            return Vec::new();
        }
        idle.retain(|&index| {
            self.remove(index);
            let other_dps = self.get_dps(stat);
            self.add(index);
            // Those which give CPU or powergrid can be used for that, even if damage gets lower
            let gives_fitting = self.inputs.types[self.groups[index].get_example()].gives_fitting;
            is_raised(other_dps, dps) || gives_fitting && is_changed(dps, other_dps)
        });
        idle.into_iter().map(|index| &self.groups[index]).collect()
    }
    // Returns false if there is no place
    fn add(&mut self, index: usize) -> bool {
        while self.item_uids[index].len() < 2 {
            match self.add_item(self.groups[index].get_example()) {
                Some(item_uid) => self.item_uids[index].push(item_uid),
                None => return false,
            }
        }
        true
    }
    fn remove(&mut self, index: usize) {
        while let Some(item_uid) = self.item_uids[index].pop() {
            self.sol.remove_opt_dmg_item(item_uid);
        }
    }
    fn add_item(&mut self, type_index: usize) -> Option<UItemId> {
        self.sol
            .add_opt_dmg_item(self.fit_uid, &self.inputs.get_example(type_index).item)
    }
    fn get_dps(&mut self, stat: &OptDmgStat) -> PValue {
        self.sol.get_opt_dmg_smooth_stat(self.fit_uid, stat)
    }
}
