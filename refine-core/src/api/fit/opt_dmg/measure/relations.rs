use super::{OptDmgInputs, groups::TypeGroup, together::Together};
use crate::{
    api::fit::opt_dmg::{error::OptDmgError, support::OptDmgStat},
    sol::SolCore,
    ud::UFitId,
};

/// What a type of candidates does when it is fitted together with other ones.
#[derive(Clone, Default)]
pub(super) struct OptDmgRelations {
    /// Whether it raises damage when there is everything else, but not alone. For modules, that is
    /// other modules. If it gives CPU or powergrid, lower damage counts too.
    pub(super) raises_damage: bool,
    /// Whether a module raises damage when there are rigs too.
    pub(super) raises_damage_with_rigs: bool,
    /// Types it changes values in, which they affect something with. It can change itself, if
    /// several items of the type are fitted.
    pub(super) changed_types: Vec<usize>,
    /// Types which take different amount of CPU or powergrid because of it.
    pub(super) changed_use_types: Vec<usize>,
    /// Those of them which can take less, not just more.
    pub(super) lowered_use_types: Vec<usize>,
    /// Types which can be fitted in different count because of it.
    pub(super) changed_count_limit_types: Vec<usize>,
}

impl OptDmgRelations {
    /// Iterate over types it changes in any way, some of them can be repeated.
    pub(super) fn iter_changed(&self) -> impl Iterator<Item = usize> {
        (self.changed_types.iter())
            .chain(&self.changed_use_types)
            .chain(&self.changed_count_limit_types)
            .copied()
    }
    /// Iterate over types it can make more useful, some of them can be repeated.
    pub(super) fn iter_improved(&self) -> impl Iterator<Item = usize> {
        (self.changed_types.iter())
            .chain(&self.lowered_use_types)
            .chain(&self.changed_count_limit_types)
            .copied()
    }
}

impl SolCore {
    /// Get relations for each of types. Fit should have no candidates.
    pub(super) fn find_opt_dmg_relations(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        inputs: &OptDmgInputs,
    ) -> Result<Vec<OptDmgRelations>, OptDmgError> {
        let types = &inputs.types;
        let groups = self.group_opt_dmg_types(fit_uid, inputs)?;
        let mut together = Together::new(self, fit_uid, inputs, &groups);
        let mut relations = vec![OptDmgRelations::default(); types.len()];
        // Modules are checked before there are rigs, since only modules are fitted together in most
        // cases, and it is better to know what they do on their own
        for is_rig in [false, true] {
            if !together.add_kind(is_rig) {
                together.remove_all();
                return Err(OptDmgError::TooManyTypes);
            }
            for group in together.find_damage_raises(stat, &relations) {
                let is_same_kind = types[group.get_example()].is_rig == is_rig;
                set_raises_damage(&mut relations, group, is_same_kind);
            }
        }
        together.remove_all();
        for (index, group) in groups.iter().enumerate() {
            // Something stronger could hide it when everything was fitted
            let example = group.get_example();
            for &changer in group.changers.iter() {
                let is_same_kind = types[example].is_rig || !types[groups[changer].get_example()].is_rig;
                let is_known = types[example].raises_damage_alone
                    || relations[example].raises_damage
                    || relations[example].raises_damage_with_rigs && !is_same_kind;
                if !is_known && together.is_pair_raising_damage(stat, index, changer) {
                    set_raises_damage(&mut relations, group, is_same_kind);
                }
            }
            for &changer in group.changers.iter().flat_map(|&changer| &groups[changer].types) {
                relations[changer].changed_types.extend(&group.types);
            }
            for &changer in group.use_changers.iter().flat_map(|&changer| &groups[changer].types) {
                relations[changer].changed_use_types.extend(&group.types);
                if together.can_lower_use(changer, group) {
                    relations[changer].lowered_use_types.extend(&group.types);
                }
            }
            for &changer in (group.count_limit_changers.iter()).flat_map(|&changer| &groups[changer].types) {
                relations[changer].changed_count_limit_types.extend(&group.types);
            }
        }
        Ok(relations)
    }
}

// Same kind means that there are other modules for a module, and anything for a rig
fn set_raises_damage(relations: &mut [OptDmgRelations], group: &TypeGroup, is_with_same_kind: bool) {
    for &index in group.types.iter() {
        match is_with_same_kind {
            true => relations[index].raises_damage = true,
            false => relations[index].raises_damage_with_rigs = true,
        }
    }
}
