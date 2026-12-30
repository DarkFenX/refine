use itertools::Itertools;

use super::{OptDmgInputs, inputs::OptDmgInputType, relations::OptDmgRelations};
use crate::{
    PValue,
    api::fit::opt_dmg::{error::OptDmgError, support::OptDmgStat},
    sol::SolCore,
    svc::calc::CalcAffectorAttr,
    ud::UFitId,
};

/// How candidates of a type are used.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::api::fit::opt_dmg) enum OptDmgRole {
    /// It changes nothing which matters.
    None,
    /// It changes something else than damage, so all sets of such items have to be tried, and it is
    /// fitted while the search goes through the rest.
    Fixed,
    /// It only gives CPU or powergrid, so it matters only when there is not enough of them.
    Fitting,
    /// It only changes damage, and always does it in the same way. The search picks those.
    Free,
    /// It is of no use without fixed items, but changes them, is changed by them, or works only
    /// with some rigs. Can be free when those are fitted.
    Idle,
}

impl OptDmgRole {
    /// Checks if the search can pick candidates of the type, at least with some fixed items.
    pub(in crate::api::fit::opt_dmg) fn can_be_free(self) -> bool {
        matches!(self, Self::Free | Self::Idle)
    }
}

/// Type of candidates, and how to use them.
pub(in crate::api::fit::opt_dmg) struct OptDmgType {
    pub(in crate::api::fit::opt_dmg) role: OptDmgRole,
    /// What it affects something with.
    pub(in crate::api::fit::opt_dmg) attrs: Vec<CalcAffectorAttr>,
    /// Whether there is a limit on count of its type or group.
    pub(in crate::api::fit::opt_dmg) is_limited: bool,
    /// Whether it changes calibration, count of rig or low slots, or limits on count of other
    /// items.
    pub(in crate::api::fit::opt_dmg) changes_hard_limits: bool,
    /// Whether it raises damage only when there is something else, so it can't be judged by what it
    /// does alone.
    pub(in crate::api::fit::opt_dmg) needs_others: bool,
    /// Whether it raises damage only when there are some rigs. They do not have to change each
    /// other.
    pub(in crate::api::fit::opt_dmg) needs_rigs: bool,
    /// Types it changes.
    pub(in crate::api::fit::opt_dmg) changed_types: Vec<usize>,
}

impl SolCore {
    /// Get types with their roles. Fit should have no candidates.
    pub(in crate::api::fit::opt_dmg) fn find_opt_dmg_types(
        &mut self,
        fit_uid: UFitId,
        stat: &OptDmgStat,
        inputs: &OptDmgInputs,
    ) -> Result<Vec<OptDmgType>, OptDmgError> {
        let relations = self.find_opt_dmg_relations(fit_uid, stat, inputs)?;
        Ok(make_types(&inputs.types, &relations))
    }
}

fn make_types(types: &[OptDmgInputType], relations: &[OptDmgRelations]) -> Vec<OptDmgType> {
    let changes_damage = |index: usize| types[index].changes_damage_alone || relations[index].raises_damage;
    let raises_damage = |index: usize| types[index].raises_damage_alone || relations[index].raises_damage;
    // It does not matter what happens to types which are never used. The ones which are change
    // damage or limits of the ship, give CPU or powergrid, or change other used ones. If all a
    // type does is making others take more CPU or powergrid, it is of no use
    let mut are_used = (0..types.len())
        .map(|index| {
            changes_damage(index)
                || relations[index].raises_damage_with_rigs
                || types[index].gives_fitting
                || types[index].changes_ship_limits
        })
        .collect_vec();
    while let Some(index) = (0..types.len())
        .find(|&index| !are_used[index] && relations[index].iter_improved().any(|other| are_used[other]))
    {
        are_used[index] = true;
    }
    let changed_types = (relations.iter().enumerate())
        .map(|(index, relations)| match are_used[index] {
            true => (relations.iter_changed())
                .filter(|&other| are_used[other])
                .unique()
                .collect_vec(),
            false => Vec::new(),
        })
        .collect_vec();
    let changes_fitting = |index: usize| {
        types[index].changes_fitting || relations[index].changed_use_types.iter().any(|&other| are_used[other])
    };
    let changes_hard_limits = |index: usize| {
        let changed_types = &relations[index].changed_count_limit_types;
        types[index].changes_ship_limits || changed_types.iter().any(|&other| are_used[other])
    };
    let is_related =
        |index: usize| !changed_types[index].is_empty() || changed_types.iter().any(|v| v.contains(&index));
    let modules = (0..types.len()).filter(|&index| !types[index].is_rig).collect_vec();
    let mut links = modules
        .iter()
        .flat_map(|&index| changed_types[index].iter().map(move |&other| (index, other)))
        .filter(|&(_, other)| !types[other].is_rig)
        .collect_vec();
    let mut fixed = modules
        .iter()
        .copied()
        .filter(|&index| {
            changes_hard_limits(index)
                || changes_damage(index) && changes_fitting(index)
                // What it does can't be seen when it is fitted alone
                || !changes_damage(index) && links.iter().any(|link| link.0 == index)
                || links.contains(&(index, index))
        })
        .collect_vec();
    links.retain(|link| !fixed.contains(&link.0) && !fixed.contains(&link.1));
    // Modules the search picks from should not change each other, so one of any two which do has to
    // be fixed. Every fixed one multiplies count of sets, so prefer those with more links per
    // candidate
    while !links.is_empty() {
        let get_worth = |index: usize| {
            let link_count = links.iter().filter(|link| link.0 == index || link.1 == index).count();
            PValue::from_usize(link_count) / PValue::from_usize(types[index].candidate_count)
        };
        let best = (modules.iter().copied()).max_by_key(|&index| get_worth(index)).unwrap();
        links.retain(|link| link.0 != best && link.1 != best);
        fixed.push(best);
    }
    let get_role = |index: usize| {
        let input_type = &types[index];
        let is_fixed = match input_type.is_rig {
            true => changes_damage(index) || changes_hard_limits(index) || is_related(index),
            false => fixed.contains(&index),
        };
        if is_fixed {
            OptDmgRole::Fixed
        } else if raises_damage(index) {
            OptDmgRole::Free
        } else if input_type.gives_fitting {
            OptDmgRole::Fitting
        } else if is_related(index) || relations[index].raises_damage_with_rigs {
            OptDmgRole::Idle
        } else {
            OptDmgRole::None
        }
    };
    (types.iter().enumerate())
        .map(|(index, input_type)| OptDmgType {
            role: get_role(index),
            attrs: input_type.attrs.clone(),
            is_limited: input_type.is_limited,
            changes_hard_limits: changes_hard_limits(index),
            needs_others: raises_damage(index) && !input_type.raises_damage_alone,
            needs_rigs: relations[index].raises_damage_with_rigs && !raises_damage(index),
            changed_types: changed_types[index].clone(),
        })
        .collect()
}
