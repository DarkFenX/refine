use itertools::Itertools;

use super::{
    calce_fast::{add_brain_mod_to_accum, add_cmod_to_accum},
    calce_shared::Affection,
};
use crate::{
    Value,
    nd::NAttrRounding,
    rd::RAttr,
    svc::{
        SvcCtx,
        calc::{Calc, CalcModification, CalcOp, ModAccumFast, ModSource, get_possible_brain_vals},
    },
    ud::{UItem, UItemId},
    util::RMapVec,
};

// Per operator; real fits have just a few modifications which are different and have the same one
const PERMUTATION_LIMIT: usize = 1000;

impl Calc {
    /// Returns value rounded in favor of a fit, and against it.
    ///
    /// Those are different only when EVE can show either of them.
    #[inline]
    pub(super) fn round_attr_val<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr: &RAttr,
        rounding: NAttrRounding,
        base_val: Value,
        val: Value,
        filter: &F,
    ) -> (Value, Value)
    where
        F: Fn(&ModSource) -> bool,
    {
        let optimistic_val = rounding.round_optimistic(val);
        let pessimistic_val = rounding.round_pessimistic(val);
        if pessimistic_val != optimistic_val
            && let Some(val) = self.round_half(ctx, item_uid, item, attr, rounding, base_val, filter)
        {
            return (val, val);
        }
        (optimistic_val, pessimistic_val)
    }
    /// Round a value which is on a half the way EVE does it.
    ///
    /// Which way it goes is defined by float errors. Those depend on the order of modifications
    /// with the same operator, which is random in EVE, so all the permutations are tried. Returns
    /// nothing if results are different, or if there are too many permutations.
    #[cold]
    #[inline(never)]
    fn round_half<F>(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr: &RAttr,
        rounding: NAttrRounding,
        base_val: Value,
        filter: &F,
    ) -> Option<Value>
    where
        F: Fn(&ModSource) -> bool,
    {
        let affections = self.get_affections(ctx, item_uid, item, attr.rid, filter);
        let mut rounded_val = None;
        for brain_mods in get_possible_brains(&affections)? {
            let mut accumulator = ModAccumFast::new();
            for (op, val) in brain_mods {
                add_brain_mod_to_accum(&mut accumulator, op, val, attr);
            }
            for affection in affections.iter().filter(|affection| affection.brain_part.is_none()) {
                add_cmod_to_accum(&mut accumulator, &affection.modification, attr);
            }
            for val in accumulator.get_possible_l1_vals(base_val, attr.hig, PERMUTATION_LIMIT)? {
                let val = self
                    .limit_attr_val(ctx, item_uid, attr, val)
                    .rounded_exact(rounding.digits);
                if *rounded_val.get_or_insert(val) != val {
                    return None;
                }
            }
        }
        rounded_val
    }
}

/// Get all the sets of brain modifications which sources can be combined into.
fn get_possible_brains(affections: &[Affection]) -> Option<impl Iterator<Item = Vec<(CalcOp, Value)>>> {
    let mut brain_parts = RMapVec::new();
    for affection in affections.iter() {
        if let Some((index, source)) = affection.brain_part {
            let CalcModification { op, val, .. } = affection.modification;
            brain_parts.add_entry((index, op), (source, val));
        }
    }
    let mut possible_mods = Vec::new();
    for ((_, op), sources) in brain_parts.into_iter() {
        let vals = get_possible_brain_vals(op, &sources)?;
        possible_mods.push(vals.into_iter().map(move |val| (op, val)));
    }
    Some(possible_mods.into_iter().multi_cartesian_product())
}
