use smallvec::SmallVec;

use crate::{
    Affector, AttrId, ItemId, Modification, Op, SkillLevel, Value,
    ad::AOp,
    num::ValueNiched,
    rd::{RAttr, RAttrConsts, RAttrId, REffectModStrength, RItem, RSkillEffect, RSkillSelfMod},
    svc::calc::{AggrMode, AttrValInfo, CalcAttrVals, CalcOp, ModAccumFast, ModAccumInfo},
    util::PDense,
};

// Modifiers of skill attributes are not supposed to form chains this long; the limit only keeps
// cyclic data from recursing forever
const MAX_DEPTH: u8 = 16;

/// Calculates attribute values of a skill.
pub(crate) struct SkillAttrCalc<'a, F>
where
    F: Fn(&RSkillEffect) -> bool,
{
    pub(crate) item: &'a RItem,
    pub(crate) skill_effects: &'a [RSkillEffect],
    pub(crate) skill_self_mods: &'a [RSkillSelfMod],
    pub(crate) skill_level: SkillLevel,
    pub(crate) is_effect_running: F,
    pub(crate) attrs: &'a PDense<RAttrId, RAttr>,
    pub(crate) attr_consts: &'a RAttrConsts,
}
impl<'a, F> SkillAttrCalc<'a, F>
where
    F: Fn(&RSkillEffect) -> bool,
{
    /// Strength of a modifier the skill applies to other items.
    pub(crate) fn get_strength(&self, strength: REffectModStrength) -> Value {
        match strength {
            REffectModStrength::Attr(attr_rid) => self.calc_vals(attr_rid, 0).modified_l1,
            REffectModStrength::Hardcoded(value) => value,
        }
    }
    pub(crate) fn get_vals(&self, attr_rid: RAttrId) -> CalcAttrVals {
        self.calc_vals(attr_rid, 0)
    }
    /// Attributes worth showing: the ones the item type defines, skill level, and the ones the
    /// skill modifies on itself.
    pub(crate) fn iter_attr_rids(&self) -> impl ExactSizeIterator<Item = RAttrId> + use<F> {
        let mut attr_rids = self.item.flex_data.attrs.keys().copied().collect::<Vec<_>>();
        let extra_attr_rids = self
            .attr_consts
            .skill_level
            .into_iter()
            .chain(self.skill_self_mods.iter().map(|self_mod| self_mod.affectee_attr_rid));
        for attr_rid in extra_attr_rids {
            if !attr_rids.contains(&attr_rid) {
                attr_rids.push(attr_rid);
            }
        }
        attr_rids.into_iter()
    }
    /// Modifications of an attribute of the skill, which has the passed item ID.
    pub(crate) fn get_mods(&self, attr_rid: RAttrId, item_id: ItemId) -> Vec<Modification> {
        // Level of a skill is what it is set to
        if Some(attr_rid) == self.attr_consts.skill_level {
            return Vec::new();
        }
        let attr = self.attrs.get(attr_rid).unwrap();
        let base_val = match self.item.flex_data.attrs.get(&attr_rid) {
            Some(&base_val) => base_val,
            None => attr.def_val,
        };
        let make_affector = |affector_attr_rid: Option<RAttrId>| Affector {
            item_id,
            attr_id: affector_attr_rid.map(|v| AttrId::from_aid(self.attrs.get(v).unwrap().aid)),
        };
        let mut accumulator = ModAccumInfo::new();
        for (strength, op) in self.get_self_mods(attr_rid) {
            let (val, affector_attr_rid) = match strength {
                REffectModStrength::Attr(affector_attr_rid) => (
                    self.calc_vals(affector_attr_rid, 1).modified_l1,
                    Some(affector_attr_rid),
                ),
                REffectModStrength::Hardcoded(value) => (value, None),
            };
            accumulator.add_val(
                CalcOp::from_a_op(op),
                val,
                None,
                None,
                attr.penalizable,
                self.item.base.cat_id,
                AggrMode::Stack,
                vec![make_affector(affector_attr_rid)],
            );
        }
        let mut l1_attr_info = accumulator.apply_l1_mods(AttrValInfo::new(base_val), attr.hig);
        if let Some(limiter_attr_rid) = attr.min_attr_rid {
            let limiter_val = self.calc_vals(limiter_attr_rid, 1).modified_l1;
            if limiter_val > l1_attr_info.value {
                l1_attr_info.value = limiter_val;
                l1_attr_info.effective_infos.push(make_limit_mod(
                    Op::MinLimit,
                    limiter_val,
                    make_affector(Some(limiter_attr_rid)),
                ));
            }
        }
        if let Some(limiter_attr_rid) = attr.max_attr_rid {
            let limiter_val = self.calc_vals(limiter_attr_rid, 1).modified_l1;
            if limiter_val < l1_attr_info.value {
                l1_attr_info.value = limiter_val;
                l1_attr_info.effective_infos.push(make_limit_mod(
                    Op::MaxLimit,
                    limiter_val,
                    make_affector(Some(limiter_attr_rid)),
                ));
            }
        }
        accumulator.apply_l2_mods(l1_attr_info).effective_infos
    }
    // Has to give the same values the calculator gives for an item which is modified only by
    // itself. What is left out: security zone modifier, which is not supposed to be on skills, and
    // different orders of modifications when a value is on a half
    fn calc_vals(&self, attr_rid: RAttrId, depth: u8) -> CalcAttrVals {
        let attr = self.attrs.get(attr_rid).unwrap();
        let base_val = match self.item.flex_data.attrs.get(&attr_rid) {
            Some(&base_val) => base_val,
            None => attr.def_val,
        };
        let mut accumulator = ModAccumFast::new();
        if depth < MAX_DEPTH {
            for (strength, op) in self.get_self_mods(attr_rid) {
                let val = match strength {
                    REffectModStrength::Attr(affector_attr_rid) => {
                        self.calc_vals(affector_attr_rid, depth + 1).modified_l1
                    }
                    REffectModStrength::Hardcoded(value) => value,
                };
                accumulator.add_val(
                    val,
                    CalcOp::from_a_op(op),
                    None,
                    None,
                    attr.penalizable,
                    self.item.base.cat_id,
                    AggrMode::Stack,
                    attr.hig,
                );
            }
        }
        let mut l1_val = accumulator.apply_l1_mods(base_val, attr.hig);
        if depth < MAX_DEPTH {
            if let Some(limiter_attr_rid) = attr.min_attr_rid {
                l1_val = Value::max(l1_val, self.calc_vals(limiter_attr_rid, depth + 1).modified_l1);
            }
            if let Some(limiter_attr_rid) = attr.max_attr_rid {
                l1_val = Value::min(l1_val, self.calc_vals(limiter_attr_rid, depth + 1).modified_l1);
            }
        }
        let mut l2_val = accumulator.apply_l2_mods(l1_val);
        if let Some(rounding) = attr.rounding {
            l1_val = l1_val.rounded_exact(rounding.digits);
            l2_val = l1_val;
        }
        let mut cval = CalcAttrVals {
            base: ValueNiched::from_value(base_val),
            modified_l1: l1_val,
            modified_l2: l2_val,
        };
        if Some(attr_rid) == self.attr_consts.skill_level {
            let level = self.skill_level.into_value();
            cval.modified_l1 = level;
            cval.modified_l2 = level;
        }
        cval
    }
    fn get_self_mods(&self, attr_rid: RAttrId) -> SmallVec<(REffectModStrength, AOp), 4> {
        let mut mods: SmallVec<(REffectModStrength, AOp), 4> = SmallVec::new();
        // Modifiers with the same strength source and operator overlap, and count as one
        for skill_effect in self.skill_effects.iter() {
            if skill_effect.self_mods.is_empty() || !(self.is_effect_running)(skill_effect) {
                continue;
            }
            let range = skill_effect.self_mods.start as usize..skill_effect.self_mods.end as usize;
            for self_mod in self.skill_self_mods[range].iter() {
                if self_mod.affectee_attr_rid != attr_rid {
                    continue;
                }
                let overlap = mods.iter_mut().find(|(strength, op)| {
                    *op == self_mod.op
                        && match (strength, self_mod.strength) {
                            (REffectModStrength::Attr(a), REffectModStrength::Attr(b)) => *a == b,
                            (REffectModStrength::Hardcoded(..), REffectModStrength::Hardcoded(..)) => true,
                            _ => false,
                        }
                });
                match overlap {
                    Some(stored) => *stored = (self_mod.strength, self_mod.op),
                    None => mods.push((self_mod.strength, self_mod.op)),
                }
            }
        }
        mods
    }
}

fn make_limit_mod(op: Op, limiter_val: Value, affector: Affector) -> Modification {
    Modification {
        op,
        initial_str: limiter_val,
        range_mult: None,
        resist_mult: None,
        stacking_mult: None,
        applied_str: limiter_val,
        affectors: vec![affector],
    }
}
