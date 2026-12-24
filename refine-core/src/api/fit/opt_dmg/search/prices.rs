use itertools::Itertools;
use smallvec::SmallVec;

use super::{
    columns::Columns,
    formula::{AttrMults, Formula, FormulaGroup, add_margin},
    items::SearchItems,
    limits::Limits,
    space::{Constraint, Room, SearchSpace},
};
use crate::{PValue, Value, util::RMap};

const PRICE_COUNT: usize = 16;
// The lowest one besides 0, in logarithm of the stat for everything there is at the start
const LOWEST_PRICE: PValue = PValue::from_finite_f64_clamped(0.01);
const PRICE_STEP: PValue = PValue::from_finite_f64_clamped(1.5);
// Less than any module has left, so that places without a module are not used
const LOWEST_VALUE: Value = Value::from_f64_unchecked(f64::NEG_INFINITY);
// Lines are not worth it if multipliers are closer than that
const MIN_GAIN: Value = Value::from_f64_clamped(1e-9);
// How much of a mixed price is for money, the rest is for a resource
const MONEY_SHARES: [PValue; 4] = [
    PValue::from_finite_f64_clamped(0.75),
    PValue::from_finite_f64_clamped(0.5),
    PValue::from_finite_f64_clamped(0.25),
    PValue::ZERO,
];
// Tables are stored for this many parts of the list of items
const PARTS: usize = 64;
// Attributes of a group for which modules share places in stacking penalty chains. For the rest of
// them, every module has the best place
const PLACED_ATTRS: usize = 2;
const MAX_GROUP_KINDS: usize = 7;
// Real ships have no more than 8 slots, and tables grow fast with their count
const MAX_SLOTS: usize = 10;

/// Results for each of prices.
type PriceRow = [Value; PRICE_COUNT];

/// Finds how much sets can give at most, by putting a price on money and resources.
///
/// Logarithm of what multiplies a part of the stat is a sum, where each module has its own share. A
/// module pays for what it uses, and only modules which are worth it are used. Whatever the price
/// is, a set can't give more than the best modules have left after they paid, plus the price of
/// everything there is to spend. For the right price, that is close to what the best set gives.
///
/// Share of a module depends on its places in stacking penalty chains, so the best way to give
/// places to modules is found for every price.
pub(super) struct Prices {
    prices: [PValue; PRICE_COUNT],
    // What is paid for
    mixes: Vec<Constraint>,
    groups: Vec<PriceGroup>,
    slot_count: usize,
}

struct PriceGroup {
    // For each attribute, how logarithm of its multiplier depends on logarithm of what modules
    // give. Damage over time is replaced with a line which is never lower
    slopes: Vec<PValue>,
    // Kinds which improve any of attributes
    kinds: Vec<usize>,
    // [mix][kind of the group][part of the item list, places in chains of attributes]
    tables: Vec<Vec<Vec<PriceRow>>>,
}

/// Rows which were calculated already.
#[derive(Default)]
pub(in crate::api::fit::opt_dmg) struct PriceCache {
    indexes: RMap<u64, usize>,
    rows: Vec<PriceRow>,
    // Mix which has shown that the last set is not good enough, it is often the case for next ones
    last_mix: usize,
    // Reused between calculations
    states: Vec<PriceRow>,
}

/// Group which gets some of the remaining modules.
struct ActiveGroup {
    // What the part of the stat would be if shares of these modules were 0
    part: PValue,
    index: usize,
    // Places in chains which are taken by the set
    taken: [usize; PLACED_ATTRS],
}

impl Prices {
    /// Returns nothing if the formula is too complex.
    pub(super) fn try_new(
        search_items: &SearchItems,
        space: &SearchSpace,
        formula: &Formula,
        slot_count: usize,
    ) -> Option<Self> {
        if slot_count > MAX_SLOTS {
            return None;
        }
        let prices = std::array::from_fn(|index| match index {
            0 => PValue::ZERO,
            _ => LOWEST_PRICE * PRICE_STEP.powi(index as i32 - 1),
        });
        let mixes = make_mixes(space);
        let group_kinds = formula
            .groups
            .iter()
            .map(|group| {
                (0..space.kinds.len())
                    .filter(|&kind| {
                        let kind_attrs = &space.kinds[kind].attrs;
                        group.attrs.iter().any(|attr| kind_attrs.contains(&attr.attr))
                    })
                    .collect_vec()
            })
            .collect_vec();
        // Kinds which are in several groups pay a part of the price in each of them
        let kind_shares = (0..space.kinds.len())
            .map(|kind| {
                PValue::ONE / PValue::from_usize(group_kinds.iter().filter(|kinds| kinds.contains(&kind)).count())
            })
            .collect_vec();
        let groups = formula
            .groups
            .iter()
            .zip(group_kinds)
            .map(|(formula_group, kinds)| {
                if kinds.len() > MAX_GROUP_KINDS {
                    return None;
                }
                let mut group = PriceGroup {
                    slopes: (formula_group.attrs.iter())
                        .map(|attr| formula_group.get_slope(attr))
                        .collect(),
                    kinds,
                    tables: Vec::new(),
                };
                group.tables = mixes
                    .iter()
                    .map(|mix| {
                        group
                            .kinds
                            .iter()
                            .map(|&kind| {
                                let costs = prices.map(|price| price * kind_shares[kind]);
                                group.make_table(search_items, space, formula_group, mix, kind, &costs, slot_count)
                            })
                            .collect()
                    })
                    .collect();
                Some(group)
            })
            .collect::<Option<_>>()?;
        Some(Self {
            prices,
            mixes,
            groups,
            slot_count,
        })
    }
    /// Checks if the stat can be at least the passed one.
    ///
    /// Multipliers should be of the set with limits in the remaining slots, and the spare part is
    /// how much more than needed they give.
    pub(super) fn can_reach(
        &self,
        cache: &mut PriceCache,
        space: &SearchSpace,
        formula: &Formula,
        limits: &Limits,
        set_columns: &Columns,
        mults: &AttrMults,
        left: &[usize],
        from: usize,
        room: Room,
        min_dps: PValue,
        spare: Value,
    ) -> bool {
        let mut rest = formula.rest;
        let mut active: SmallVec<[ActiveGroup; 4]> = SmallVec::new();
        for (index, (group, formula_group)) in self.groups.iter().zip(&formula.groups).enumerate() {
            let mut gain = Value::ZERO;
            if let Some(steps) = &formula_group.steps {
                let (damage, rate) = formula_group.split_mults(mults);
                let part = formula_group.part * damage;
                let highest = part * steps.get_mult(rate);
                if group.kinds.iter().all(|&kind| left[kind] == 0) {
                    rest += highest;
                    continue;
                }
                let lowest_mult = (highest.into_value() - spare) / part;
                let Some(offset) = steps.get_offset(rate, lowest_mult) else {
                    return false;
                };
                gain = offset;
            }
            let mut taken = [0; PLACED_ATTRS];
            for (attr_index, (slope, formula_attr)) in group.slopes.iter().zip(&formula_group.attrs).enumerate() {
                let set_count = set_columns
                    .get(formula_attr.attr)
                    .iter()
                    .take_while(|&&grade| grade > 0)
                    .count();
                if let Some(taken) = taken.get_mut(attr_index) {
                    *taken = set_count;
                }
                // Modules of the set are given the best places, but the remaining ones can have
                // better grades. What it changes is the highest for the best grades
                gain += mults[formula_attr.attr].ln() * *slope;
                for (place, &grade) in limits.get(formula_attr.attr).iter().enumerate() {
                    gain -= formula_attr.get_place_mult(grade, set_count + place).ln() * *slope;
                }
            }
            let part = formula_group.part * gain.exp();
            match group.kinds.iter().all(|&kind| left[kind] == 0) {
                true => rest += part,
                false => active.push(ActiveGroup { part, index, taken }),
            }
        }
        let last_mix = cache.last_mix;
        for mix in std::iter::once(last_mix).chain((0..self.mixes.len()).filter(|&mix| mix != last_mix)) {
            let rows: SmallVec<[usize; 4]> = active
                .iter()
                .map(|group| self.get_row(cache, space, mix, group, left, from))
                .collect();
            let rows: SmallVec<[&PriceRow; 4]> = rows.into_iter().map(|row| &cache.rows[row]).collect();
            if !self.can_reach_with_mix(&active, &rows, self.mixes[mix].get_room(room), rest, min_dps) {
                cache.last_mix = mix;
                return false;
            }
        }
        true
    }
    fn can_reach_with_mix(
        &self,
        groups: &[ActiveGroup],
        rows: &[&PriceRow],
        room: Value,
        rest: Value,
        min_dps: PValue,
    ) -> bool {
        // Each group has everything there is to spend
        let highest: SmallVec<[PValue; 4]> = rows
            .iter()
            .map(|row| {
                let gains: PriceRow = std::array::from_fn(|index| row[index] + room * self.prices[index]);
                get_lowest(&gains).max(Value::ZERO).exp()
            })
            .collect();
        let parts = || groups.iter().map(|group| group.part);
        let mut highest_dps = rest;
        for (part, &mult) in parts().zip(&highest) {
            highest_dps += part * mult;
        }
        let spare = add_margin(PValue::from_finite_value_clamped(highest_dps)) - min_dps;
        if spare < Value::ZERO {
            return false;
        }
        if groups.len() < 2 {
            return true;
        }
        // Groups share what there is to spend. Multipliers are replaced with lines, which are not
        // lower between the highest one, and the lowest one which can be enough when other groups
        // have the highest ones
        let mut constant = rest;
        let mut slopes: SmallVec<[PValue; 4]> = SmallVec::new();
        for (part, &highest) in parts().zip(&highest) {
            let lowest = PValue::ONE.max_value(highest.into_value() - spare / part);
            let (highest_gain, lowest_gain) = (highest.ln(), lowest.ln());
            let slope = match highest_gain - lowest_gain > MIN_GAIN {
                true => PValue::from_finite_value_clamped((highest - lowest) / (highest_gain - lowest_gain)),
                false => highest,
            };
            constant += (lowest.into_value() - lowest_gain * slope) * part;
            slopes.push(part * slope);
        }
        let scale = slopes.iter().copied().max().unwrap();
        let mut best = Value::MAX;
        for price in self.prices.map(|price| price * scale) {
            let gains = slopes
                .iter()
                .zip(rows)
                .map(|(&slope, row)| self.get_row_value(row, price / slope) * slope);
            let gain = room * price + gains.sum::<Value>();
            if gain >= best {
                // It only grows after that
                break;
            }
            best = gain;
        }
        add_margin(PValue::from_finite_value_clamped(constant + best)) >= min_dps
    }
    // Values between prices are on a line, which is not lower than actual ones
    fn get_row_value(&self, row: &PriceRow, price: PValue) -> Value {
        let index = self.prices.partition_point(|&v| v <= price);
        if index >= PRICE_COUNT {
            return row[PRICE_COUNT - 1];
        }
        let (price1, price2) = (self.prices[index - 1], self.prices[index]);
        let share = (price - price1) / (price2 - price1);
        row[index - 1] + (row[index] - row[index - 1]) * share
    }
    fn get_row(
        &self,
        cache: &mut PriceCache,
        space: &SearchSpace,
        mix: usize,
        active: &ActiveGroup,
        left: &[usize],
        from: usize,
    ) -> usize {
        let group = &self.groups[active.index];
        let part = from * PARTS / space.items.len();
        // Each number takes 4 bits, and has its own place. Groups have different count of kinds, so
        // that there are zeros for the missing ones
        let key = [mix, active.index]
            .into_iter()
            .chain(active.taken)
            .chain(group.kinds.iter().map(|&kind| left[kind]))
            .chain(std::iter::repeat_n(0, MAX_GROUP_KINDS - group.kinds.len()))
            .fold(part as u64, |key, value| key << 4 | value as u64);
        if let Some(&index) = cache.indexes.get(&key) {
            return index;
        }
        let counts: SmallVec<[usize; MAX_GROUP_KINDS]> = group.kinds.iter().map(|&kind| left[kind]).collect();
        let row = group.make_row(&mut cache.states, mix, part, active.taken, &counts, self.slot_count);
        cache.rows.push(row);
        cache.indexes.insert(key, cache.rows.len() - 1);
        cache.rows.len() - 1
    }
}

impl PriceGroup {
    fn get_second_place_count(&self, slot_count: usize) -> usize {
        match self.slopes.len() >= PLACED_ATTRS {
            true => slot_count,
            false => 1,
        }
    }
    // What the best item of a kind has left after it paid, for every part of the item list, and
    // every place in chains
    fn make_table(
        &self,
        search_items: &SearchItems,
        space: &SearchSpace,
        formula_group: &FormulaGroup,
        mix: &Constraint,
        kind: usize,
        costs: &[PValue; PRICE_COUNT],
        slot_count: usize,
    ) -> Vec<PriceRow> {
        let second_count = self.get_second_place_count(slot_count);
        let row_count = slot_count * second_count;
        let mut table = vec![[LOWEST_VALUE; PRICE_COUNT]; PARTS * row_count];
        let mut position = space.items.len();
        for part in (0..PARTS).rev() {
            if part + 1 < PARTS {
                table.copy_within((part + 1) * row_count..(part + 2) * row_count, part * row_count);
            }
            while position > (part * space.items.len()).div_ceil(PARTS) {
                position -= 1;
                if space.items[position].kind != kind {
                    continue;
                }
                let item = &search_items.list[space.items[position].index];
                let need = mix.get_need(item);
                let item_costs = costs.map(|cost| need * cost);
                let get_share = |attr_index: usize, place: usize| match formula_group.attrs.get(attr_index) {
                    Some(attr) => attr.get_place_mult(item.grades[attr.attr], place).ln() * self.slopes[attr_index],
                    None => Value::ZERO,
                };
                let first_shares: SmallVec<[Value; 8]> = (0..slot_count).map(|place| get_share(0, place)).collect();
                let second_shares: SmallVec<[Value; 8]> = (0..second_count).map(|place| get_share(1, place)).collect();
                let other_share = (PLACED_ATTRS..self.slopes.len())
                    .map(|attr_index| get_share(attr_index, 0))
                    .sum::<Value>();
                for (index, row) in table[part * row_count..][..row_count].iter_mut().enumerate() {
                    let share = first_shares[index / second_count] + second_shares[index % second_count] + other_share;
                    for (value, cost) in row.iter_mut().zip(item_costs) {
                        *value = (*value).max(share - cost);
                    }
                }
            }
        }
        table
    }
    // What the best modules have left together, when places in chains are given to them in the best
    // way
    fn make_row(
        &self,
        states: &mut Vec<PriceRow>,
        mix: usize,
        part: usize,
        taken: [usize; PLACED_ATTRS],
        counts: &[usize],
        slot_count: usize,
    ) -> PriceRow {
        let second_count = self.get_second_place_count(slot_count);
        let has_second = second_count > 1;
        let total = counts.iter().sum::<usize>();
        // Places of the 1st attribute are given in order. State is how many modules of each kind
        // have them, and a mask of places of the 2nd attribute which are given
        let mask_count = if has_second { 1 << total } else { 1 };
        let used_count = counts.iter().map(|count| count + 1).product::<usize>();
        states.clear();
        states.resize(used_count * mask_count, [LOWEST_VALUE; PRICE_COUNT]);
        states[0] = [Value::ZERO; PRICE_COUNT];
        for used in 0..used_count {
            let mut used_left = used;
            let used_counts: SmallVec<[usize; MAX_GROUP_KINDS]> = counts
                .iter()
                .map(|count| {
                    let used_count = used_left % (count + 1);
                    used_left /= count + 1;
                    used_count
                })
                .collect();
            let place = used_counts.iter().sum::<usize>();
            for mask in (0..mask_count).filter(|mask: &usize| !has_second || mask.count_ones() as usize == place) {
                let state = states[used * mask_count + mask];
                let mut next_used = 1;
                for (kind, (&count, &kind_used)) in counts.iter().zip(&used_counts).enumerate() {
                    if kind_used < count {
                        let rows = &self.tables[mix][kind][part * slot_count * second_count..]
                            [(taken[0] + place) * second_count..][..second_count];
                        for second_place in
                            (0..if has_second { total } else { 1 }).filter(|place| mask & 1 << place == 0)
                        {
                            let (row, next_mask) = match has_second {
                                true => (&rows[taken[1] + second_place], mask | 1 << second_place),
                                false => (&rows[0], 0),
                            };
                            let next_state = &mut states[(used + next_used) * mask_count + next_mask];
                            // Everything is read before it is written, this way several values are
                            // processed at once
                            *next_state = std::array::from_fn(|index| next_state[index].max(state[index] + row[index]));
                        }
                    }
                    next_used *= count + 1;
                }
            }
        }
        states[used_count * mask_count - 1]
    }
}

// Money, and its mixes with each scarce resource, where a typical amount of each is 1
fn make_mixes(space: &SearchSpace) -> Vec<Constraint> {
    let (money, resources) = space.get_constraints().split_first().unwrap();
    let make_mix = |resource: Option<&Constraint>, money_share: PValue| {
        let resource_share = PValue::from_finite_value_clamped(PValue::ONE - money_share);
        Constraint {
            money: money.scale * money_share,
            cpu: resource.map_or(PValue::ZERO, |v| v.cpu * v.scale * resource_share),
            powergrid: resource.map_or(PValue::ZERO, |v| v.powergrid * v.scale * resource_share),
            scale: PValue::ONE,
        }
    };
    std::iter::once(make_mix(None, PValue::ONE))
        .chain(
            resources
                .iter()
                .flat_map(|resource| MONEY_SHARES.map(|share| make_mix(Some(resource), share))),
        )
        .collect()
}

// Several values are compared at once
fn get_lowest(row: &PriceRow) -> Value {
    let (chunks, _) = row.as_chunks::<4>();
    let lowest = (chunks.iter().copied())
        .reduce(|lowest, chunk| std::array::from_fn(|index| lowest[index].min(chunk[index])))
        .unwrap();
    lowest.into_iter().min().unwrap()
}
