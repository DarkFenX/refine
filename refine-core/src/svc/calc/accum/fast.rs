//! This is attribute calculator designed to be used for attribute calculation.
//!
//! It has more bloated brother, which is built to calculate attribute value, and provide info about
//! what went into it. Since they duplicate each other, when doing any changes, MAKE SURE TO APPLY
//! THEM TO BOTH.

use std::{cmp::Ordering, collections::hash_map::Entry};

use bitflags::bitflags;
use smallvec::SmallVec;

use super::shared::{
    AddMath, AddMathAdd, AddMathSub, MultMath, MultMathDiv, MultMathMul, MultMathPerc, PENALTY_MULTS, is_penal,
    penalize_mult_change,
};
use crate::{
    PValue, UnitInterval, Value,
    ad::AItemCatId,
    svc::calc::{AggrKey, AggrMode, CalcOp},
    util::{RMap, get_permutations},
};

// Attributes with more modifications per operator are rare
const MAIN_CAPACITY: usize = 8;

pub(in crate::svc::calc) struct ModAccumFast {
    touched: SubAccums,
    l1_pre_assign: AccumAssign,
    l1_pre_mul: AccumMul,
    l1_pre_div: AccumDiv,
    l1_add: AccumAdd,
    l1_sub: AccumSub,
    l1_post_mul: AccumMul,
    l1_post_div: AccumDiv,
    l1_post_perc: AccumPerc,
    l1_post_assign: AccumAssign,
    l2_add: AccumAdd,
    l2_mul: AccumMul,
}
impl ModAccumFast {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            touched: SubAccums::empty(),
            l1_pre_assign: AccumAssign::new(),
            l1_pre_mul: AccumMul::new(),
            l1_pre_div: AccumDiv::new(),
            l1_add: AccumAdd::new(),
            l1_sub: AccumSub::new(),
            l1_post_mul: AccumMul::new(),
            l1_post_div: AccumDiv::new(),
            l1_post_perc: AccumPerc::new(),
            l1_post_assign: AccumAssign::new(),
            l2_add: AccumAdd::new(),
            l2_mul: AccumMul::new(),
        }
    }
    pub(in crate::svc::calc) fn add_val(
        &mut self,
        val: Value,
        op: CalcOp,
        proj_mult: Option<PValue>,
        res_mult: Option<UnitInterval>,
        attr_pen: bool,
        item_cat: AItemCatId,
        aggr_mode: AggrMode,
        attr_hig: bool,
    ) {
        match op {
            CalcOp::L1PreAssign => {
                self.touched.insert(SubAccums::L1_PRE_ASSIGN);
                self.l1_pre_assign
                    .add_val(val, proj_mult, res_mult, aggr_mode, attr_hig)
            }
            CalcOp::L1PreMul => {
                self.touched.insert(SubAccums::L1_PRE_MUL);
                self.l1_pre_mul
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
            CalcOp::L1PreDiv => {
                self.touched.insert(SubAccums::L1_PRE_DIV);
                self.l1_pre_div
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
            CalcOp::L1Add => {
                self.touched.insert(SubAccums::L1_ADD);
                self.l1_add.add_raw_val(val, proj_mult, res_mult, aggr_mode)
            }
            CalcOp::L1Sub => {
                self.touched.insert(SubAccums::L1_SUB);
                self.l1_sub.add_raw_val(val, proj_mult, res_mult, aggr_mode)
            }
            CalcOp::L1PostMul => {
                self.touched.insert(SubAccums::L1_POST_MUL);
                self.l1_post_mul
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
            CalcOp::L1PostMulImmune => {
                self.touched.insert(SubAccums::L1_POST_MUL);
                self.l1_post_mul.add_raw_val(val, proj_mult, res_mult, aggr_mode, false)
            }
            CalcOp::L1PostDiv => {
                self.touched.insert(SubAccums::L1_POST_DIV);
                self.l1_post_div
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
            CalcOp::L1PostPerc => {
                self.touched.insert(SubAccums::L1_POST_PERC);
                self.l1_post_perc
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
            CalcOp::L1PostPercImmune => {
                self.touched.insert(SubAccums::L1_POST_PERC);
                self.l1_post_perc
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, false)
            }
            CalcOp::L1PostAssign => {
                self.touched.insert(SubAccums::L1_POST_ASSIGN);
                self.l1_post_assign
                    .add_val(val, proj_mult, res_mult, aggr_mode, attr_hig)
            }
            CalcOp::L2Add => {
                self.touched.insert(SubAccums::L2_ADD);
                self.l2_add.add_raw_val(val, proj_mult, res_mult, aggr_mode)
            }
            CalcOp::L2Mul => {
                self.touched.insert(SubAccums::L2_MUL);
                self.l2_mul
                    .add_raw_val(val, proj_mult, res_mult, aggr_mode, is_penal(attr_pen, &item_cat))
            }
        };
    }
    pub(in crate::svc::calc) fn apply_l1_mods(&mut self, base_val: Value, attr_hig: bool) -> Value {
        let mut val = base_val;
        if self.touched.contains(SubAccums::L1_PRE_ASSIGN) {
            val = self.l1_pre_assign.modify_val(val, attr_hig);
        }
        if self.touched.contains(SubAccums::L1_PRE_MUL) {
            val = self.l1_pre_mul.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_PRE_DIV) {
            val = self.l1_pre_div.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_ADD) {
            val = self.l1_add.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_SUB) {
            val = self.l1_sub.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_POST_MUL) {
            val = self.l1_post_mul.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_POST_DIV) {
            val = self.l1_post_div.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_POST_PERC) {
            val = self.l1_post_perc.modify_val(val);
        }
        if self.touched.contains(SubAccums::L1_POST_ASSIGN) {
            val = self.l1_post_assign.modify_val(val, attr_hig);
        }
        val
    }
    /// Get all the values modifications can give, which can be different in some cases if
    /// modifications are applied in different order.
    ///
    /// Returns nothing if there are more permutations per operator than the limit allows.
    pub(in crate::svc::calc) fn get_possible_l1_vals(
        &mut self,
        base_val: Value,
        attr_hig: bool,
        permutation_limit: usize,
    ) -> Option<Vec<Value>> {
        let vals = self.l1_pre_assign.get_possible_vals(vec![base_val], attr_hig);
        let vals = self.l1_pre_mul.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_pre_div.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_add.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_sub.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_post_mul.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_post_div.get_possible_vals(vals, permutation_limit)?;
        let vals = self.l1_post_perc.get_possible_vals(vals, permutation_limit)?;
        Some(self.l1_post_assign.get_possible_vals(vals, attr_hig))
    }
    pub(in crate::svc::calc) fn apply_l2_mods(&mut self, mut val: Value) -> Value {
        if self.touched.contains(SubAccums::L2_ADD) {
            val = self.l2_add.modify_val(val);
        }
        if self.touched.contains(SubAccums::L2_MUL) {
            val = self.l2_mul.modify_val(val);
        }
        val
    }
    pub(in crate::svc::calc) fn reset(&mut self) {
        let Self {
            touched,
            l1_pre_assign,
            l1_pre_mul,
            l1_pre_div,
            l1_add,
            l1_sub,
            l1_post_mul,
            l1_post_div,
            l1_post_perc,
            l1_post_assign,
            l2_add,
            l2_mul,
        } = self;
        if touched.is_empty() {
            return;
        }
        if touched.contains(SubAccums::L1_PRE_ASSIGN) {
            l1_pre_assign.reset();
        }
        if touched.contains(SubAccums::L1_PRE_MUL) {
            l1_pre_mul.reset();
        }
        if touched.contains(SubAccums::L1_PRE_DIV) {
            l1_pre_div.reset();
        }
        if touched.contains(SubAccums::L1_ADD) {
            l1_add.reset();
        }
        if touched.contains(SubAccums::L1_SUB) {
            l1_sub.reset();
        }
        if touched.contains(SubAccums::L1_POST_MUL) {
            l1_post_mul.reset();
        }
        if touched.contains(SubAccums::L1_POST_DIV) {
            l1_post_div.reset();
        }
        if touched.contains(SubAccums::L1_POST_PERC) {
            l1_post_perc.reset();
        }
        if touched.contains(SubAccums::L1_POST_ASSIGN) {
            l1_post_assign.reset();
        }
        if touched.contains(SubAccums::L2_ADD) {
            l2_add.reset();
        }
        if touched.contains(SubAccums::L2_MUL) {
            l2_mul.reset();
        }
        *touched = SubAccums::empty();
    }
}

bitflags! {
    struct SubAccums: u16 {
        const L1_PRE_ASSIGN = 1 << 0;
        const L1_PRE_MUL = 1 << 1;
        const L1_PRE_DIV = 1 << 2;
        const L1_ADD = 1 << 3;
        const L1_SUB = 1 << 4;
        const L1_POST_MUL = 1 << 5;
        const L1_POST_DIV = 1 << 6;
        const L1_POST_PERC = 1 << 7;
        const L1_POST_ASSIGN = 1 << 8;
        const L2_ADD = 1 << 9;
        const L2_MUL = 1 << 10;
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Assignment
////////////////////////////////////////////////////////////////////////////////////////////////////
struct AccumAssign {
    /// Best seen non-aggregable assignment
    main: Option<Value>,
    // Aggregable assignments
    aggr_min: AggrMin,
    aggr_max: AggrMax,
}
impl AccumAssign {
    fn new() -> Self {
        Self {
            main: None,
            aggr_min: AggrMin::new(),
            aggr_max: AggrMax::new(),
        }
    }
    fn reset(&mut self) {
        self.main = None;
        self.aggr_min.reset();
        self.aggr_max.reset();
    }
    fn add_val(
        &mut self,
        val: Value,
        proj_mult: Option<PValue>,
        res_mult: Option<UnitInterval>,
        aggr_mode: AggrMode,
        attr_hig: bool,
    ) {
        // Projection/resist multipliers affect assign operations differently: if any of multipliers
        // is zero, then modification is not applied altogether, otherwise it is applied fully.
        // There are no such modifiers in EVE, but the lib makes it to work this way.
        if proj_mult == Some(PValue::ZERO) || res_mult == Some(UnitInterval::ZERO) {
            return;
        };
        match aggr_mode {
            // Overwrite main value only if there is no stored assignment yet, or if passed
            // assignment is "better", according to the high-is-good flag
            AggrMode::Stack => match &self.main {
                Some(main) => {
                    if let (Ordering::Greater, true) | (Ordering::Less, false) = (val.cmp(main), attr_hig) {
                        self.main = Some(val)
                    }
                }
                None => self.main = Some(val),
            },
            // Store asignment in its original format for aggregation
            AggrMode::Min(key) => self.aggr_min.add_val(key, val),
            AggrMode::Max(key) => self.aggr_max.add_val(key, val),
        }
    }
    fn modify_val(&mut self, base: Value, attr_hig: bool) -> Value {
        self.extract_best_val(attr_hig).unwrap_or(base)
    }
    fn get_possible_vals(&mut self, vals: Vec<Value>, attr_hig: bool) -> Vec<Value> {
        match self.extract_best_val(attr_hig) {
            Some(val) => vec![val],
            None => vals,
        }
    }
    fn extract_best_val(&mut self, attr_hig: bool) -> Option<Value> {
        if self.main.is_some() || !self.aggr_min.is_empty() || !self.aggr_max.is_empty() {
            let iter_main = self.main.into_iter();
            let iter_min = self.aggr_min.drain_values();
            let iter_max = self.aggr_max.drain_values();
            let chain = iter_main.chain(iter_min).chain(iter_max);
            // Pick best assignment across all containers, and use it
            return match attr_hig {
                true => chain.max(),
                false => chain.min(),
            };
        }
        None
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Additive accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
type AccumAdd = AddAccum<AddMathAdd>;
type AccumSub = AddAccum<AddMathSub>;

struct AddAccum<M>
where
    M: AddMath,
{
    // Raw values, applied one by one
    main: SmallVec<Value, MAIN_CAPACITY>,
    // Aggregable, raw
    aggr_min: AggrMin,
    aggr_max: AggrMax,
    math: std::marker::PhantomData<M>,
}
impl<M> AddAccum<M>
where
    M: AddMath,
{
    fn new() -> Self {
        Self {
            main: SmallVec::new(),
            aggr_min: AggrMin::new(),
            aggr_max: AggrMax::new(),
            math: std::marker::PhantomData,
        }
    }
    fn reset(&mut self) {
        self.main.clear();
        self.aggr_min.reset();
        self.aggr_max.reset();
    }
    fn add_raw_val(
        &mut self,
        raw: Value,
        proj_mult: Option<PValue>,
        res_mult: Option<UnitInterval>,
        aggr_mode: AggrMode,
    ) {
        let raw = M::diminish_raw(raw, proj_mult, res_mult);
        match aggr_mode {
            AggrMode::Stack => self.main.push(raw),
            // Store addition in its original format for aggregation
            AggrMode::Min(key) => self.aggr_min.add_val(key, raw),
            AggrMode::Max(key) => self.aggr_max.add_val(key, raw),
        }
    }
    fn modify_val(&mut self, base: Value) -> Value {
        self.distribute_aggr();
        self.main.iter().fold(base, |val, &raw| M::apply_raw(val, raw))
    }
    fn get_possible_vals(&mut self, vals: Vec<Value>, permutation_limit: usize) -> Option<Vec<Value>> {
        self.distribute_aggr();
        apply_permutations(vals, &self.main, M::apply_raw, permutation_limit)
    }
    #[inline(always)]
    fn distribute_aggr(&mut self) {
        if !self.aggr_min.is_empty() {
            self.main.extend(self.aggr_min.drain_values());
        }
        if !self.aggr_max.is_empty() {
            self.main.extend(self.aggr_max.drain_values());
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Multiplicative accumulator
////////////////////////////////////////////////////////////////////////////////////////////////////
type AccumMul = MultAccum<MultMathMul>;
type AccumDiv = MultAccum<MultMathDiv>;
type AccumPerc = MultAccum<MultMathPerc>;

struct MultAccum<M>
where
    M: MultMath,
{
    // Raw values, applied one by one
    main: SmallVec<Value, MAIN_CAPACITY>,
    // Penalizable, internally stored in form of mult change
    pens: Pens<M>,
    // Aggregable, stored in raw form of value with penalization flag
    aggr_min: AggrPenMin,
    aggr_max: AggrPenMax,
}
impl<M> MultAccum<M>
where
    M: MultMath,
{
    fn new() -> Self {
        Self {
            main: SmallVec::new(),
            pens: Pens::new(),
            aggr_min: AggrPenMin::new(),
            aggr_max: AggrPenMax::new(),
        }
    }
    fn reset(&mut self) {
        self.main.clear();
        self.pens.reset();
        self.aggr_min.reset();
        self.aggr_max.reset();
    }
    fn add_raw_val(
        &mut self,
        raw: Value,
        proj_mult: Option<PValue>,
        res_mult: Option<UnitInterval>,
        aggr_mode: AggrMode,
        pen: bool,
    ) {
        if !M::check_raw(raw) {
            return;
        }
        let raw = M::diminish_raw(raw, proj_mult, res_mult);
        match aggr_mode {
            AggrMode::Stack => Self::add_raw_stacking(&mut self.main, &mut self.pens, raw, pen),
            AggrMode::Min(key) => self.aggr_min.add_val(key, PenEntry { raw, pen }),
            AggrMode::Max(key) => self.aggr_max.add_val(key, PenEntry { raw, pen }),
        }
    }
    fn modify_val(&mut self, base: Value) -> Value {
        self.distribute_aggr();
        let val = self.main.iter().fold(base, |val, &raw| M::apply_raw(val, raw));
        match self.pens.is_empty() {
            true => val,
            false => val * self.pens.get_mult(),
        }
    }
    fn get_possible_vals(&mut self, vals: Vec<Value>, permutation_limit: usize) -> Option<Vec<Value>> {
        self.distribute_aggr();
        let mut vals = apply_permutations(vals, &self.main, M::apply_raw, permutation_limit)?;
        // Order of penalized modifications is defined by their strength
        if !self.pens.is_empty() {
            let mult = self.pens.get_mult();
            vals.iter_mut().for_each(|val| *val *= mult);
        }
        Some(vals)
    }
    #[inline(always)]
    fn distribute_aggr(&mut self) {
        if !self.aggr_min.is_empty() {
            for aggr_entry in self.aggr_min.drain_values() {
                Self::add_raw_stacking(&mut self.main, &mut self.pens, aggr_entry.raw, aggr_entry.pen);
            }
        }
        if !self.aggr_max.is_empty() {
            for aggr_entry in self.aggr_max.drain_values() {
                Self::add_raw_stacking(&mut self.main, &mut self.pens, aggr_entry.raw, aggr_entry.pen);
            }
        }
    }
    fn add_raw_stacking(main: &mut SmallVec<Value, MAIN_CAPACITY>, pens: &mut Pens<M>, raw: Value, pen: bool) {
        match pen {
            true => pens.add_raw(raw),
            false => main.push(raw),
        }
    }
}

struct Pens<M>
where
    M: MultMath,
{
    neg: PenVals,
    pos: PenVals,
    math: std::marker::PhantomData<M>,
}
impl<M> Pens<M>
where
    M: MultMath,
{
    fn new() -> Self {
        Self {
            neg: PenVals::new(),
            pos: PenVals::new(),
            math: std::marker::PhantomData,
        }
    }
    fn reset(&mut self) {
        self.neg.len = 0;
        self.pos.len = 0;
    }
    fn is_empty(&self) -> bool {
        self.neg.is_empty() && self.pos.is_empty()
    }
    fn add_raw(&mut self, raw: Value) {
        let mult_change = M::raw_to_mult_change(raw);
        match mult_change.cmp(&Value::ZERO) {
            Ordering::Less => self.neg.add(mult_change, neg_key),
            Ordering::Equal => (),
            Ordering::Greater => self.pos.add(mult_change, pos_key),
        }
    }
    fn get_mult(&mut self) -> Value {
        let mult = apply_penalty_chain(Value::ONE, self.neg.sorted(neg_key));
        apply_penalty_chain(mult, self.pos.sorted(pos_key))
    }
}

// Custom container for penalties, to avoid allocations altogether
struct PenVals {
    vals: [Value; PENALTY_MULTS.len()],
    len: usize,
}
impl PenVals {
    fn new() -> Self {
        Self {
            vals: [Value::ZERO; PENALTY_MULTS.len()],
            len: 0,
        }
    }
    fn is_empty(&self) -> bool {
        self.len == 0
    }
    fn add(&mut self, val: Value, key: fn(Value) -> Value) {
        if self.len < self.vals.len() {
            self.vals[self.len] = val;
            self.len += 1;
            return;
        }
        // Long penalty chains are considered unlikely
        std::hint::cold_path();
        // Replace the weakest mult change, if new one is stronger
        let (weakest_idx, weakest_val) = self.vals.iter().enumerate().max_by_key(|(_, v)| key(**v)).unwrap();
        if key(val) < key(*weakest_val) {
            self.vals[weakest_idx] = val;
        }
    }
    fn sorted(&mut self, key: fn(Value) -> Value) -> &[Value] {
        let vals = &mut self.vals[..self.len];
        vals.sort_unstable_by_key(|v| key(*v));
        vals
    }
}

fn neg_key(val: Value) -> Value {
    val
}
fn pos_key(val: Value) -> Value {
    -val
}

fn apply_permutations(
    vals: Vec<Value>,
    raws: &[Value],
    apply_raw: fn(Value, Value) -> Value,
    permutation_limit: usize,
) -> Option<Vec<Value>> {
    let mut possible_vals = Vec::new();
    for raws in get_permutations(raws, permutation_limit)? {
        for &val in vals.iter() {
            let possible_val = raws.iter().fold(val, |val, &raw| apply_raw(val, raw));
            if !possible_vals.contains(&possible_val) {
                possible_vals.push(possible_val);
            }
        }
    }
    Some(possible_vals)
}

fn apply_penalty_chain(mult: Value, mult_changes: &[Value]) -> Value {
    std::iter::zip(mult_changes, PENALTY_MULTS).fold(mult, |mult, (&mult_change, pen_mult)| {
        mult * penalize_mult_change(mult_change, pen_mult)
    })
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Key-based aggregation maps
////////////////////////////////////////////////////////////////////////////////////////////////////
type AggrMin = AggrStore<Value, AggrArbiterValMin>;
type AggrMax = AggrStore<Value, AggrArbiterValMax>;
type AggrPenMin = AggrStore<PenEntry, AggrArbiterPenMin>;
type AggrPenMax = AggrStore<PenEntry, AggrArbiterPenMax>;

struct PenEntry {
    raw: Value,
    pen: bool,
}

struct AggrStore<T, R> {
    data: RMap<AggrKey, T>,
    arbiter: std::marker::PhantomData<R>,
}
impl<T, R> AggrStore<T, R> {
    fn new() -> Self {
        Self {
            data: RMap::new(),
            arbiter: std::marker::PhantomData,
        }
    }
    fn reset(&mut self) {
        // Should be drained if values were used (which should be pretty much always), but reset for
        // safety anyway
        if !self.data.is_empty() {
            self.data.clear();
        }
    }
    fn add_val(&mut self, aggr_key: AggrKey, added: T)
    where
        R: AggrArbiter<Item = T>,
    {
        match self.data.entry(aggr_key) {
            Entry::Occupied(mut entry) => {
                if R::is_added_better(entry.get(), &added) {
                    entry.insert(added);
                }
            }
            Entry::Vacant(entry) => {
                entry.insert(added);
            }
        }
    }
    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    fn drain_values(&mut self) -> impl ExactSizeIterator<Item = T> {
        self.data.drain().map(|v| v.1)
    }
}

trait AggrArbiter {
    type Item;
    fn is_added_better(stored: &Self::Item, added: &Self::Item) -> bool;
}

struct AggrArbiterValMin;
impl AggrArbiter for AggrArbiterValMin {
    type Item = Value;
    fn is_added_better(stored: &Self::Item, added: &Self::Item) -> bool {
        added < stored
    }
}
struct AggrArbiterValMax;
impl AggrArbiter for AggrArbiterValMax {
    type Item = Value;
    fn is_added_better(stored: &Self::Item, added: &Self::Item) -> bool {
        added > stored
    }
}
struct AggrArbiterPenMin;
impl AggrArbiter for AggrArbiterPenMin {
    type Item = PenEntry;
    fn is_added_better(stored: &Self::Item, added: &Self::Item) -> bool {
        match added.raw.cmp(&stored.raw) {
            Ordering::Greater => false,
            Ordering::Equal => !added.pen && stored.pen,
            Ordering::Less => true,
        }
    }
}
struct AggrArbiterPenMax;
impl AggrArbiter for AggrArbiterPenMax {
    type Item = PenEntry;
    fn is_added_better(stored: &Self::Item, added: &Self::Item) -> bool {
        match added.raw.cmp(&stored.raw) {
            Ordering::Greater => true,
            Ordering::Equal => !added.pen && stored.pen,
            Ordering::Less => false,
        }
    }
}
