use itertools::Itertools;

use super::basis::SearchInput;
use crate::{
    AddMode, ModuleRack, ModuleState, PValue, RemoveMode, Value,
    ad::AItemId,
    api::fit::opt_dmg::measure::OptDmgAlone,
    rd::RAttrId,
    sol::SolCore,
    svc::calc::CalcAffectorAttr,
    ud::{UFitId, UItemId, UItemMutationRequest},
};

// Relative difference of the stat which can come from the order of calculations
const SAME_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-9);
// The same, when nothing but the changed value is different
const CHANGE_TOLERANCE: PValue = PValue::from_finite_f64_clamped(1e-12);

/// Module which can have any values of attributes its effects use.
struct StandIn {
    type_aid: AItemId,
    state: ModuleState,
    mutator_type_aid: Option<AItemId>,
    // Values which make it do nothing
    neutral_values: Vec<(RAttrId, Value)>,
}

/// Modules which act like any of candidates when they are fitted together.
///
/// They are used to find how attributes of candidates change the stat, one by one.
pub(super) struct StandIns {
    modules: Vec<StandIn>,
    pub(super) attrs: Vec<StandInAttr>,
}

/// Attribute of a stand-in the stat depends on.
#[derive(Clone, PartialEq)]
pub(super) struct StandInAttr {
    stand_in: usize,
    attr: CalcAffectorAttr,
    pub(super) neutral: Value,
    /// Value of a candidate which is the most different from the neutral one.
    pub(super) extreme: Value,
}

impl StandInAttr {
    /// Checks if modules have a part of a set bonus, instead of making weapons better on their own.
    pub(super) fn is_set_bonus(&self) -> bool {
        self.attr.is_added
    }
}

/// Stand-ins fitted into slots. Each slot has all of them, those which are not needed do nothing.
pub(super) struct StandInRack {
    // [slot][stand-in]
    module_uids: Vec<Vec<UItemId>>,
    // [slot][attribute], values which modules have at the moment
    values: Vec<Vec<Value>>,
}

impl StandIns {
    pub(super) fn get_neutral_values(&self) -> Vec<Value> {
        self.attrs.iter().map(|attr| attr.neutral).collect()
    }
    pub(super) fn get_candidate_values(&self, type_attrs: &[CalcAffectorAttr], alone: &OptDmgAlone) -> Vec<Value> {
        self.attrs
            .iter()
            .map(
                |attr| match type_attrs.iter().position(|type_attr| *type_attr == attr.attr) {
                    Some(position) => alone.values[position],
                    None => attr.neutral,
                },
            )
            .collect()
    }
}

impl SolCore {
    /// Fit stand-ins. Returns nothing if there is no space for modules, or if there are no
    /// stand-ins which do nothing by default.
    pub(super) fn make_opt_dmg_stand_ins(
        &mut self,
        fit_uid: UFitId,
        input: &SearchInput,
    ) -> Option<(StandIns, StandInRack)> {
        let mut stand_ins = make_stand_ins(input)?;
        let mut rack = self.fit_opt_dmg_stand_ins(fit_uid, input.slot_count, &stand_ins)?;
        // Some attributes affect something the stat does not depend on. Others matter only when
        // there is something else, so they are checked both alone and together
        let mut are_needed = vec![false; stand_ins.attrs.len()];
        let neutral = stand_ins.get_neutral_values();
        let extreme = stand_ins.attrs.iter().map(|attr| attr.extreme).collect_vec();
        let mut set_values = |sol: &mut Self, values: &[Value]| {
            for slot in 0..input.slot_count {
                for (attr, &value) in values.iter().enumerate() {
                    sol.set_opt_dmg_stand_in_value(&stand_ins, &mut rack, slot, attr, value);
                }
            }
        };
        let mut calc_dps = |sol: &mut Self, values: &[Value]| {
            set_values(sol, values);
            sol.get_opt_dmg_smooth_stat(fit_uid, &input.plan.stat)
        };
        let base_dps = calc_dps(self, &neutral);
        let highest_dps = calc_dps(self, &extreme);
        for (context, other, context_dps) in [(&neutral, &extreme, base_dps), (&extreme, &neutral, highest_dps)] {
            for (attr, is_needed) in are_needed.iter_mut().enumerate() {
                let mut values = context.clone();
                values[attr] = other[attr];
                *is_needed |= (calc_dps(self, &values) - context_dps).abs() > context_dps * CHANGE_TOLERANCE;
            }
        }
        // Those which are not needed are left with values which do nothing
        set_values(self, &neutral);
        if (base_dps - input.base_dps).abs() > input.base_dps * SAME_TOLERANCE {
            self.remove_opt_dmg_stand_ins(rack);
            return None;
        }
        // Set bonuses go last
        let order = (0..stand_ins.attrs.len())
            .filter(|&index| are_needed[index])
            .sorted_by_key(|&index| stand_ins.attrs[index].is_set_bonus())
            .collect_vec();
        stand_ins.attrs = order.iter().map(|&index| stand_ins.attrs[index].clone()).collect();
        for values in rack.values.iter_mut() {
            *values = order.iter().map(|&index| values[index]).collect();
        }
        Some((stand_ins, rack))
    }
    // Returns nothing if there is no space for modules
    fn fit_opt_dmg_stand_ins(
        &mut self,
        fit_uid: UFitId,
        slot_count: usize,
        stand_ins: &StandIns,
    ) -> Option<StandInRack> {
        self.reuse.merged_items_cache.clear();
        let mut rack = StandInRack {
            module_uids: vec![Vec::with_capacity(stand_ins.modules.len()); slot_count],
            values: vec![stand_ins.get_neutral_values(); slot_count],
        };
        for module_uids in rack.module_uids.iter_mut() {
            for stand_in in stand_ins.modules.iter() {
                let result = self.internal_add_module(
                    fit_uid,
                    ModuleRack::Low,
                    AddMode::Equip,
                    stand_in.type_aid,
                    stand_in.state,
                    stand_in.mutator_type_aid.map(|mutator_type_aid| UItemMutationRequest {
                        mutator_type_aid,
                        attrs: Vec::new(),
                    }),
                    None,
                );
                let Ok(module_uid) = result else {
                    self.remove_opt_dmg_stand_ins(rack);
                    return None;
                };
                module_uids.push(module_uid);
                for &(attr_rid, value) in stand_in.neutral_values.iter() {
                    self.set_opt_dmg_stand_in_attr(module_uid, attr_rid, value);
                }
            }
        }
        Some(rack)
    }
    pub(super) fn remove_opt_dmg_stand_ins(&mut self, rack: StandInRack) {
        self.reuse.merged_items_cache.clear();
        for module_uid in rack.module_uids.into_iter().flatten() {
            self.internal_remove_module(module_uid, RemoveMode::Free);
        }
    }
    /// Set value of an attribute for a stand-in of a slot.
    pub(super) fn set_opt_dmg_stand_in_value(
        &mut self,
        stand_ins: &StandIns,
        rack: &mut StandInRack,
        slot: usize,
        attr: usize,
        value: Value,
    ) {
        if rack.values[slot][attr] != value {
            rack.values[slot][attr] = value;
            let stand_in_attr = &stand_ins.attrs[attr];
            let module_uid = rack.module_uids[slot][stand_in_attr.stand_in];
            self.set_opt_dmg_stand_in_attr(module_uid, stand_in_attr.attr.attr_rid, value);
        }
    }
    fn set_opt_dmg_stand_in_attr(&mut self, module_uid: UItemId, attr_rid: RAttrId, value: Value) {
        self.svc
            .override_item_attr_val(&self.u_data, module_uid, attr_rid, value);
    }
}

// Picks types which have all attributes together
fn make_stand_ins(input: &SearchInput) -> Option<StandIns> {
    let plan = input.plan;
    let candidates = &input.candidates.list;
    // The first candidate of each type which can be turned off
    let sources = candidates
        .iter()
        .unique_by(|candidate| plan.candidates[candidate.index].type_index)
        .map(|candidate| {
            (
                &plan.candidates[candidate.index].item,
                &plan.get_type(candidate.index).attrs,
            )
        })
        .filter(|(_, attrs)| attrs.iter().all(|attr| attr.neutral.is_some()))
        .collect_vec();
    let mut left: Vec<StandInAttr> = Vec::new();
    for candidate in candidates.iter() {
        let type_attrs = &plan.get_type(candidate.index).attrs;
        for (type_attr, &value) in type_attrs.iter().zip(&candidate.alone.values) {
            let Some(neutral) = type_attr.neutral else {
                continue;
            };
            match left.iter_mut().find(|attr| attr.attr == *type_attr) {
                Some(attr) if (value - neutral).abs() > (attr.extreme - neutral).abs() => attr.extreme = value,
                Some(..) => (),
                None => left.push(StandInAttr {
                    stand_in: 0,
                    attr: type_attr.clone(),
                    neutral,
                    extreme: value,
                }),
            }
        }
    }
    left.retain(|attr| attr.extreme != attr.neutral);
    let mut stand_ins = StandIns {
        modules: Vec::new(),
        attrs: Vec::new(),
    };
    while !left.is_empty() {
        let get_count =
            |type_attrs: &[CalcAffectorAttr]| left.iter().filter(|attr| type_attrs.contains(&attr.attr)).count();
        let (item, type_attrs) = sources
            .iter()
            .max_by_key(|(_, type_attrs)| get_count(type_attrs))
            .filter(|(_, type_attrs)| get_count(type_attrs) > 0)?;
        for mut attr in left.extract_if(.., |attr| type_attrs.contains(&attr.attr)) {
            attr.stand_in = stand_ins.modules.len();
            stand_ins.attrs.push(attr);
        }
        stand_ins.modules.push(StandIn {
            type_aid: item.type_aid,
            state: item.state,
            mutator_type_aid: item.mutation.as_ref().map(|mutation| mutation.mutator_type_aid),
            neutral_values: type_attrs
                .iter()
                .filter_map(|attr| Some((attr.attr_rid, attr.neutral?)))
                .collect(),
        });
    }
    Some(stand_ins)
}
