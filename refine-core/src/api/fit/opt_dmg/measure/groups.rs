use std::cmp::Reverse;

use super::{OptDmgInputs, together::Together};
use crate::{
    PValue, Value, api::fit::opt_dmg::error::OptDmgError, sol::SolCore, svc::calc::CalcAffectorAttr, ud::UFitId,
};

/// Types which do the same to everything else, and which are changed by the same types.
///
/// There can be more types than positions in a rack, so just one type of a group is fitted to find
/// out what all of them do.
pub(super) struct TypeGroup {
    // The strongest ones go first
    pub(super) types: Vec<usize>,
    /// Groups which change values types of this one affect something with, by their positions.
    pub(super) changers: Vec<usize>,
    /// Groups which change how much CPU and powergrid types of this one take.
    pub(super) use_changers: Vec<usize>,
    /// Groups which change how many items of types of this one there can be.
    pub(super) count_limit_changers: Vec<usize>,
}
impl TypeGroup {
    pub(super) fn get_example(&self) -> usize {
        self.types[0]
    }
}

/// What a type is like when examples of all groups are fitted.
#[derive(PartialEq)]
pub(super) struct TypeContext {
    /// Whether the type does something with each of its attributes.
    pub(super) are_attrs_active: Vec<bool>,
    // All of these are in ascending order
    pub(super) changers: Vec<usize>,
    pub(super) use_changers: Vec<usize>,
    pub(super) count_limit_changers: Vec<usize>,
}

impl SolCore {
    /// Put types into groups. Types which do nothing are left out.
    pub(super) fn group_opt_dmg_types(
        &mut self,
        fit_uid: UFitId,
        inputs: &OptDmgInputs,
    ) -> Result<Vec<TypeGroup>, OptDmgError> {
        let mut groups = group_by_modifiers(inputs);
        // Types with the same modifiers can be changed by different ones, e.g. if they belong to
        // different item groups. A type which is changed can do something it does not do alone, so
        // repeat it until there is nothing new
        loop {
            let mut together = Together::new(self, fit_uid, inputs, &groups);
            let new_groups = split_by_context(&mut together, &groups);
            together.remove_all();
            let new_groups = new_groups.ok_or(OptDmgError::TooManyTypes)?;
            let is_done = new_groups.len() == groups.len();
            groups = new_groups;
            if is_done {
                return Ok(groups);
            }
        }
    }
}

fn group_by_modifiers(inputs: &OptDmgInputs) -> Vec<TypeGroup> {
    let mut groups: Vec<TypeGroup> = Vec::new();
    for index in 0..inputs.types.len() {
        let input_type = &inputs.types[index];
        if input_type.attrs.is_empty() && !input_type.changes_damage_alone && !input_type.gives_fitting {
            continue;
        }
        match (groups.iter_mut()).find(|group| have_same_modifiers(inputs, group.get_example(), index)) {
            Some(group) => group.types.push(index),
            None => groups.push(TypeGroup {
                types: vec![index],
                changers: Vec::new(),
                use_changers: Vec::new(),
                count_limit_changers: Vec::new(),
            }),
        }
    }
    for group in groups.iter_mut() {
        (group.types).sort_by_key(|&index| Reverse(get_strength(inputs, index)));
    }
    groups
}

fn have_same_modifiers(inputs: &OptDmgInputs, a: usize, b: usize) -> bool {
    let get_attrs = |index: usize| {
        iter_attr_values(inputs, index)
            .map(|(attr, value)| (attr, attr.is_active(value)))
            .collect::<Vec<_>>()
    };
    let (attrs, other_attrs) = (get_attrs(a), get_attrs(b));
    inputs.types[a].is_rig == inputs.types[b].is_rig
        && attrs.len() == other_attrs.len()
        && attrs.iter().all(|attr| other_attrs.contains(attr))
}
// How far values are from those which do nothing
fn get_strength(inputs: &OptDmgInputs, index: usize) -> PValue {
    iter_attr_values(inputs, index)
        .map(|(attr, value)| {
            let neutral = attr.neutral.unwrap_or(Value::ZERO);
            (value - neutral).abs() / neutral.abs().max(PValue::ONE)
        })
        .max()
        .unwrap_or(PValue::ZERO)
}
fn iter_attr_values(inputs: &OptDmgInputs, index: usize) -> impl Iterator<Item = (&CalcAffectorAttr, Value)> {
    let values = &inputs.get_example(index).alone.values;
    inputs.types[index].attrs.iter().zip(values.iter().copied())
}
// Each type is fitted for a moment next to examples of all groups. Returns nothing if there is no
// place for that
fn split_by_context(together: &mut Together, groups: &[TypeGroup]) -> Option<Vec<TypeGroup>> {
    if !together.add_all() {
        return None;
    }
    let mut new_groups = Vec::with_capacity(groups.len());
    for group in groups {
        let mut parts: Vec<(TypeContext, Vec<usize>)> = Vec::new();
        for &index in group.types.iter() {
            let context = together.get_context(index)?;
            match parts.iter_mut().find(|(other_context, _)| *other_context == context) {
                Some((_, types)) => types.push(index),
                None => parts.push((context, vec![index])),
            }
        }
        new_groups.extend(parts.into_iter().map(|(context, types)| TypeGroup {
            types,
            changers: context.changers,
            use_changers: context.use_changers,
            count_limit_changers: context.count_limit_changers,
        }));
    }
    Some(new_groups)
}
