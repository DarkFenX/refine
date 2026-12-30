use std::collections::hash_map::Entry;

use itertools::Itertools;
use lender::Lender;

use super::{
    item_data::ItemData,
    item_history_entry::ItemHistoryEntry,
    item_info::ItemInfo,
    kind::ReactiveKind,
    shared::{ItemDataVec, TickCount},
    ship_stats::ReactiveShipStats,
    tick_iter::ReactiveSimTickIter,
};
use crate::{
    Count, PValue, Value,
    num::ValueNiched,
    svc::{
        EffectSpec, SvcCtx,
        calc::{Calc, CalcAttrVals, calce_reactive::shared::SIG_ROUND_DIGITS},
        funcs,
    },
    ud::{UFitId, UItemId},
    util::{DmgKinds, RMap, ROrdSet},
};

const FALLBACK_RESONANCE: CalcAttrVals = CalcAttrVals {
    base: ValueNiched::from_value(Value::ONE),
    modified_l1: Value::ONE,
    modified_l2: Value::ONE,
};

impl Calc {
    pub(super) fn reactive_run_simulation(&mut self, ctx: &SvcCtx, kind: ReactiveKind, fit_uid: UFitId) {
        let fit = ctx.u_data.fits.get(fit_uid);
        let Some(ship_uid) = fit.ship else {
            // Since there were no calculated values stored in sim prior to simulation, and we are
            // setting unadapted values - effectively values of resonances do not change, and no
            // updates needed
            self.set_fit_reactives_unadapted(ctx, kind, fit_uid, false);
            return;
        };
        // Keys in this map have to be sorted, since it defines reactive hardener order in
        // simulation history, which hashes vectors with history entries
        let mut item_datas = self.get_fit_reactive_item_datas(ctx, kind, fit_uid);
        // If the map is empty, no setting fallbacks needed, they were set in the data getter
        if item_datas.is_empty() {
            return;
        }
        let dps_profile = ctx.u_data.get_fit_reactive_incoming_dps_resolved(fit);
        // Most simulations find a loop within this many ticks
        let mut tick_history = ROrdSet::with_capacity(16);
        // Run "zero" simulation tick - write initial results and record initial state in history
        let mut tick_history_entry = ItemDataVec::with_capacity(item_datas.len());
        for item_data in item_datas.iter() {
            // Sets unadapted values, since info contains unadapted resonance values
            self.set_reactive_result(ctx, kind, item_data.info.uid, item_data.info.resos, false);
            // Round resonances for the zero history tick. Later they will be rounded by function
            // which adapts resonances to damage
            let item_history_entry =
                ItemHistoryEntry::new(item_data.info.uid, PValue::ZERO, &item_data.info.resos, true);
            tick_history_entry.push(item_history_entry);
        }
        tick_history.insert(tick_history_entry);
        // Run simulation
        let mut tick_iter = ReactiveSimTickIter::new(item_datas.iter());
        while let Some(tick_data) = tick_iter.next() {
            // For each reactive hardener, calculate damage received during this tick
            let Some(ship_stats) = self.get_ship_stats(ctx, kind, ship_uid) else {
                for item_data in item_datas.iter() {
                    // Any issues with ship resonance fetch should happen on the very first sim
                    // tick, so results should coincide to default state
                    self.set_reactive_unadapted(ctx, kind, item_data.info.uid, false);
                }
                return;
            };
            for item_data in item_datas.iter_mut() {
                item_data.taken_dmg.em += dps_profile.em * ship_stats.resos.em * tick_data.time_passed;
                item_data.taken_dmg.thermal += dps_profile.thermal * ship_stats.resos.thermal * tick_data.time_passed;
                item_data.taken_dmg.kinetic += dps_profile.kinetic * ship_stats.resos.kinetic * tick_data.time_passed;
                item_data.taken_dmg.explosive +=
                    dps_profile.explosive * ship_stats.resos.explosive * tick_data.time_passed;
                if let Some(breacher) = dps_profile.breacher {
                    let breacher_dps = breacher
                        .absolute_max
                        .min(breacher.relative_max.into_pvalue() * ship_stats.total_hp);
                    // Breacher counts as EM damage for some reason
                    item_data.taken_dmg.em += breacher_dps * ship_stats.breacher_reso * tick_data.time_passed;
                }
            }
            // If reactive hardener just finished its cycle, make resist switch
            for &cycled_item_idx in tick_data.cycled.iter() {
                let cycled_item_data = item_datas.get_mut(cycled_item_idx);
                let mut taken_dmg = DmgKinds {
                    em: Value::ZERO,
                    thermal: Value::ZERO,
                    kinetic: Value::ZERO,
                    explosive: Value::ZERO,
                };
                // Extract damage ship taken during reactive hardener cycle, replacing it with 0's
                std::mem::swap(&mut taken_dmg, &mut cycled_item_data.taken_dmg);
                let next_resos = get_next_resonances(
                    self.reactive
                        .get_kind_data(kind)
                        .resonances
                        .get(&cycled_item_data.info.uid)
                        .unwrap()
                        .unwrap(),
                    taken_dmg,
                    cycled_item_data.info.shift_amount,
                );
                // Write new resonances to results, letting everyone know about the changes. This is
                // needed to get updated ship resonances next tick.
                self.set_reactive_result(ctx, kind, cycled_item_data.info.uid, next_resos, true);
            }
            // Compose history entry of current tick
            let mut tick_history_entry = ItemDataVec::with_capacity(item_datas.len());
            for (item_idx, item_data) in item_datas.iter().enumerate() {
                let item_cycle_time = *tick_data.cycle_times.get(item_idx);
                let item_resos = self
                    .reactive
                    .get_kind_data(kind)
                    .resonances
                    .get(&item_data.info.uid)
                    .unwrap()
                    .unwrap();
                let item_history_entry = ItemHistoryEntry::new(item_data.info.uid, item_cycle_time, &item_resos, false);
                tick_history_entry.push(item_history_entry);
            }
            // See if we're in a loop, if we are - calculate average resists across tick states
            // which are within the loop
            let (history_idx, inserted) = tick_history.insert_and_get_index(tick_history_entry);
            if !inserted {
                // If there was no need to adapt (= sim history contains only zero tick data), set
                // unadapted resonances as results to avoid unnecessary for this case rounding.
                // Normal process uses history values, which contains rounded resonances
                if tick_history.len() <= 1 {
                    for item_data in item_datas.iter() {
                        self.set_reactive_result(ctx, kind, item_data.info.uid, item_data.info.resos, false);
                    }
                    return;
                }
                let avg_resos = get_average_resonances(&tick_history[history_idx..]);
                self.set_partial_fit_reactives_result(ctx, kind, avg_resos, &item_datas);
                return;
            }
        }
        // If we didn't find any reactive hardener state loops during specified count of sim ticks,
        // calculate average resonances based on whole history, excluding initial adaptation period
        let ticks_to_ignore = estimate_initial_adaptation_ticks(&item_datas, &tick_history);
        // Never ignore more than half of the history
        let ticks_to_ignore = ticks_to_ignore.min(tick_history.len() / 2);
        let avg_resos = get_average_resonances(&tick_history[ticks_to_ignore..]);
        self.set_partial_fit_reactives_result(ctx, kind, avg_resos, &item_datas);
    }
    fn get_ship_stats(&mut self, ctx: &SvcCtx, kind: ReactiveKind, ship_uid: UItemId) -> Option<ReactiveShipStats> {
        let attr_consts = ctx.ac();
        let reso_attr_rids = kind.get_reso_attr_rids(ctx);
        // Fail if ship is not loaded, or any of resonance attributes are not available
        let em_reso = PValue::from_finite_value_clamped(self.get_item_oattr_ol1(ctx, ship_uid, reso_attr_rids.em)?);
        let therm_reso =
            PValue::from_finite_value_clamped(self.get_item_oattr_ol1(ctx, ship_uid, reso_attr_rids.thermal)?);
        let kin_reso =
            PValue::from_finite_value_clamped(self.get_item_oattr_ol1(ctx, ship_uid, reso_attr_rids.kinetic)?);
        let expl_reso =
            PValue::from_finite_value_clamped(self.get_item_oattr_ol1(ctx, ship_uid, reso_attr_rids.explosive)?);
        // Do not require breacher resist and HP attributes
        let breach_reso = PValue::from_finite_value_clamped(self.get_item_oattr_ffb_l2(
            ctx,
            ship_uid,
            attr_consts.breacher_pod_dmg_resist,
            Value::ONE,
        ));
        let shield_hp = PValue::from_finite_value_clamped(self.get_item_oattr_ffb_l2(
            ctx,
            ship_uid,
            attr_consts.shield_capacity,
            Value::ZERO,
        ));
        let armor_hp = PValue::from_finite_value_clamped(self.get_item_oattr_ffb_l2(
            ctx,
            ship_uid,
            attr_consts.armor_hp,
            Value::ZERO,
        ));
        let hull_hp =
            PValue::from_finite_value_clamped(self.get_item_oattr_ffb_l2(ctx, ship_uid, attr_consts.hp, Value::ZERO));
        Some(ReactiveShipStats {
            resos: DmgKinds {
                em: em_reso,
                thermal: therm_reso,
                kinetic: kin_reso,
                explosive: expl_reso,
            },
            breacher_reso: breach_reso,
            total_hp: shield_hp + armor_hp + hull_hp,
        })
    }
    fn get_fit_reactive_item_datas(
        &mut self,
        ctx: &SvcCtx,
        kind: ReactiveKind,
        fit_uid: UFitId,
    ) -> ItemDataVec<ItemData> {
        let mut reactive_datas = ItemDataVec::new();
        for item_uid in self
            .reactive
            .get_kind_data(kind)
            .by_fit
            .get(fit_uid)
            .copied()
            .collect_vec()
        {
            let Some(reactive_attrs) = self.get_reactive_item_data(ctx, kind, item_uid) else {
                // Whenever a reactive hardener has unacceptable for sim attributes, set unadapted
                // values and don't add it to the map. No updates needed, since this method should
                // be called before sim makes any change
                self.set_reactive_unadapted(ctx, kind, item_uid, false);
                continue;
            };
            reactive_datas.push(reactive_attrs);
        }
        reactive_datas
    }
    fn get_reactive_item_data(&mut self, ctx: &SvcCtx, kind: ReactiveKind, item_uid: UItemId) -> Option<ItemData> {
        // Get resonances bypassing postprocessing functions, since we already installed them
        let reso_attr_rids = kind.get_reso_attr_rids(ctx);
        let res_em = self.get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.em)?;
        let res_therm = self.get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.thermal)?;
        let res_kin = self.get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.kinetic)?;
        let res_expl = self.get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.explosive)?;
        if res_em.modified_l1 == Value::ONE
            && res_therm.modified_l1 == Value::ONE
            && res_kin.modified_l1 == Value::ONE
            && res_expl.modified_l1 == Value::ONE
        {
            return None;
        }
        // Other attributes using regular getters
        // Divide by 100 for convenience - raw form of shift amount is defined in percentages, while
        // resonances are in absolute form
        let shift_amount = self.get_item_oattr_ol1(ctx, item_uid, ctx.ac().resist_shift_amount)? / Value::HUNDRED;
        if shift_amount <= Value::ZERO {
            return None;
        }
        let reactive_espec = EffectSpec::new(item_uid, kind.get_effect_rid(ctx)?);
        let cycle_duration = funcs::get_espec_duration_s(ctx, self, reactive_espec)?;
        let reactive_info = ItemInfo::new(
            item_uid,
            res_em,
            res_therm,
            res_kin,
            res_expl,
            cycle_duration,
            PValue::from_finite_value_clamped(shift_amount),
        );
        Some(ItemData::new(reactive_info))
    }
    /// Set resonances to unadapted values in sim storage for all reactive hardeners of requested
    /// fit
    fn set_fit_reactives_unadapted(&mut self, ctx: &SvcCtx, kind: ReactiveKind, fit_uid: UFitId, trigger_recalc: bool) {
        for item_uid in self
            .reactive
            .get_kind_data(kind)
            .by_fit
            .get(fit_uid)
            .copied()
            .collect_vec()
        {
            self.set_reactive_unadapted(ctx, kind, item_uid, trigger_recalc);
        }
    }
    fn set_reactive_unadapted(&mut self, ctx: &SvcCtx, kind: ReactiveKind, item_uid: UItemId, trigger_recalc: bool) {
        let reso_attr_rids = kind.get_reso_attr_rids(ctx);
        let em = self
            .get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.em)
            .unwrap_or(FALLBACK_RESONANCE);
        let therm = self
            .get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.thermal)
            .unwrap_or(FALLBACK_RESONANCE);
        let kin = self
            .get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.kinetic)
            .unwrap_or(FALLBACK_RESONANCE);
        let expl = self
            .get_item_oattr_ofull_nopp(ctx, item_uid, reso_attr_rids.explosive)
            .unwrap_or(FALLBACK_RESONANCE);
        let reactive_resos = DmgKinds {
            em,
            thermal: therm,
            kinetic: kin,
            explosive: expl,
        };
        self.set_reactive_result(ctx, kind, item_uid, reactive_resos, trigger_recalc);
    }
    // Result application methods
    fn set_reactive_result(
        &mut self,
        ctx: &SvcCtx,
        kind: ReactiveKind,
        item_uid: UItemId,
        new_resos: DmgKinds<CalcAttrVals>,
        trigger_recalc: bool,
    ) {
        let old_resos = self
            .reactive
            .get_kind_data_mut(kind)
            .resonances
            .get_mut(&item_uid)
            .unwrap()
            .replace(new_resos);
        if trigger_recalc {
            let reso_attr_rids = kind.get_reso_attr_rids(ctx);
            // Do not force for attributes whose values did not change
            if old_resos.is_none_or(|o| o.em.modified_l1 != new_resos.em.modified_l1) {
                self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.em);
            }
            if old_resos.is_none_or(|o| o.thermal.modified_l1 != new_resos.thermal.modified_l1) {
                self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.thermal);
            }
            if old_resos.is_none_or(|o| o.kinetic.modified_l1 != new_resos.kinetic.modified_l1) {
                self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.kinetic);
            }
            if old_resos.is_none_or(|o| o.explosive.modified_l1 != new_resos.explosive.modified_l1) {
                self.force_oattr_postproc_recalc(ctx, item_uid, reso_attr_rids.explosive);
            }
        }
    }
    fn set_partial_fit_reactives_result(
        &mut self,
        ctx: &SvcCtx,
        kind: ReactiveKind,
        resos: RMap<UItemId, DmgKinds<Value>>,
        item_datas: &ItemDataVec<ItemData>,
    ) {
        for item_data in item_datas.iter() {
            // Average resonance is what passed as resonances for this method; average resonance
            // getter might not return resonances for all reactive hardeners, and it's hard to trace
            // when/why this might happen. For safety, just use unadapted values in that case
            let item_resos = match resos.get(&item_data.info.uid) {
                Some(item_avg_resos) => DmgKinds {
                    em: CalcAttrVals {
                        base: item_data.info.resos.em.base,
                        modified_l1: item_avg_resos.em,
                        modified_l2: item_avg_resos.em,
                    },
                    thermal: CalcAttrVals {
                        base: item_data.info.resos.thermal.base,
                        modified_l1: item_avg_resos.thermal,
                        modified_l2: item_avg_resos.thermal,
                    },
                    kinetic: CalcAttrVals {
                        base: item_data.info.resos.kinetic.base,
                        modified_l1: item_avg_resos.kinetic,
                        modified_l2: item_avg_resos.kinetic,
                    },
                    explosive: CalcAttrVals {
                        base: item_data.info.resos.explosive.base,
                        modified_l1: item_avg_resos.explosive,
                        modified_l2: item_avg_resos.explosive,
                    },
                },
                None => item_data.info.resos,
            };
            self.set_reactive_result(ctx, kind, item_data.info.uid, item_resos, true)
        }
    }
}

fn get_next_resonances(
    mut resonances: DmgKinds<CalcAttrVals>,
    taken_dmg: DmgKinds<Value>,
    shift_amount: PValue,
) -> DmgKinds<CalcAttrVals> {
    // Rounding in this function to avoid float errors serves two purposes:
    // 1) it helps in history loop detection;
    // 2) it helps to avoid weird results in unrealistic edge cases, e.g. reactive hardener which
    // starts 0/0/100/0 and shifts towards 0/100/0/0 with steps of 10.
    // We borrow resistances from at least 2 resist types, possibly more if ship didn't take any
    // damage of those types
    let donors = taken_dmg.iter().filter(|v| **v <= Value::ZERO).count().max(2);
    let recipients = 4 - donors;
    // There can be 4 donors (and thus 0 recipients) in case no damage is received, which can happen
    // when resists reach 100% / resonance reaches 0
    if recipients == 0 {
        return resonances;
    }
    let recipients = Value::from_f64_unchecked(recipients as f64);
    // Indices are against damage type container, i.e. order is EM, explosive, kinetic, thermal.
    // When equal damage is received across several damage types, those which come earlier in this
    // list will be picked as donors. EVE uses this order for both armor and shield hardeners. It
    // matches ascending resonance attribute IDs on both layers, but the actual reason is unknown.
    let mut sorted_indices: [usize; 4] = [0, 3, 2, 1];
    sorted_indices.sort_by_key(|v| taken_dmg[*v]); // This sort has to be stable
    let mut total_transferred = Value::ZERO;
    // Donate
    for index in sorted_indices[..donors].iter() {
        let current_value = resonances[*index];
        // Can't borrow more than it has
        let to_donate = Value::from_pvalue(shift_amount)
            .min(Value::ONE - current_value.modified_l1)
            .sig_rounded(SIG_ROUND_DIGITS);
        total_transferred += to_donate;
        let new_value = (current_value.modified_l1 + to_donate).sig_rounded(SIG_ROUND_DIGITS);
        resonances[*index] = CalcAttrVals {
            base: current_value.base,
            modified_l1: new_value,
            modified_l2: new_value,
        };
    }
    // Distribute
    let take_limit = (total_transferred / recipients).sig_rounded(SIG_ROUND_DIGITS);
    let mut to_distribute = total_transferred;
    for index in sorted_indices.iter().rev() {
        let current_value = resonances[*index];
        // Can't give more than set threshold, more than we have, and more than target res can take
        let to_take = [take_limit, current_value.modified_l1, to_distribute]
            .into_iter()
            .min()
            .unwrap();
        to_distribute -= to_take;
        let new_value = (current_value.modified_l1 - to_take).sig_rounded(SIG_ROUND_DIGITS);
        resonances[*index] = CalcAttrVals {
            base: current_value.base,
            modified_l1: new_value,
            modified_l2: new_value,
        };
        if to_distribute <= Value::ZERO {
            break;
        }
    }
    resonances
}

fn get_average_resonances<'a, H>(tick_history: H) -> RMap<UItemId, DmgKinds<Value>>
where
    H: IntoIterator<Item = &'a ItemDataVec<ItemHistoryEntry>>,
{
    let mut summed_resos = RMap::new();
    for tick_history_entry in tick_history {
        for item_history_entry in tick_history_entry.iter() {
            // Add resonances only when reactive hardener cycle is just starting
            if item_history_entry.cycle_time_rounded == PValue::ZERO {
                match summed_resos.entry(item_history_entry.item_uid) {
                    Entry::Vacant(entry) => {
                        entry.insert((
                            DmgKinds {
                                em: item_history_entry.resonances.em,
                                thermal: item_history_entry.resonances.thermal,
                                kinetic: item_history_entry.resonances.kinetic,
                                explosive: item_history_entry.resonances.explosive,
                            },
                            Count::ONE,
                        ));
                    }
                    Entry::Occupied(mut entry) => {
                        let (sum, count) = entry.get_mut();
                        sum.em += item_history_entry.resonances.em;
                        sum.thermal += item_history_entry.resonances.thermal;
                        sum.kinetic += item_history_entry.resonances.kinetic;
                        sum.explosive += item_history_entry.resonances.explosive;
                        *count += Count::ONE;
                    }
                }
            }
        }
    }
    let mut avg_resos = RMap::with_capacity(summed_resos.len());
    for (item_uid, (sum, count)) in summed_resos.into_iter() {
        let count = count.into_value();
        avg_resos.insert(
            item_uid,
            DmgKinds {
                em: sum.em / count,
                thermal: sum.thermal / count,
                kinetic: sum.kinetic / count,
                explosive: sum.explosive / count,
            },
        );
    }
    avg_resos
}

fn estimate_initial_adaptation_ticks(
    item_datas: &ItemDataVec<ItemData>,
    tick_history: &ROrdSet<ItemDataVec<ItemHistoryEntry>>,
) -> TickCount {
    // Get count of cycles it takes for each reactive hardener to exhaust its highest resistance
    let mut exhaustion_cycles = ItemDataVec::with_capacity(item_datas.len());
    for item_data in item_datas.iter() {
        let min_reso = [
            item_data.info.resos.em.modified_l1,
            item_data.info.resos.thermal.modified_l1,
            item_data.info.resos.kinetic.modified_l1,
            item_data.info.resos.explosive.modified_l1,
        ]
        .into_iter()
        .min()
        .unwrap();
        let item_exhaustion_cycles = Count::from_value_ceiled((Value::ONE - min_reso) / item_data.info.shift_amount);
        exhaustion_cycles.push(item_exhaustion_cycles);
    }
    // Slowest reactive hardener is the one which takes the most time to exhaust its highest
    // resistance when it's used strictly as donor
    let (slowest_item_idx, slowest_item_uid) = item_datas
        .iter()
        .enumerate()
        .max_by_key(|(i, d)| {
            d.info.cycle_duration * PValue::from_f64_unchecked(exhaustion_cycles.get(*i).into_u32() as f64)
        })
        .map(|(i, d)| (i, d.info.uid))
        .unwrap();
    // Multiply count of resistance exhaustion cycles by 2, to give reactive hardener more time for
    // 'finer' adjustments
    let slowest_cycles = *exhaustion_cycles.get(slowest_item_idx) * Count::TWO;
    if slowest_cycles == Count::ZERO {
        return 0;
    }
    // We rely on cycling time attribute to be zero in order to determine that cycle for the slowest
    // reactive hardener has just ended. It is zero for the very first tick in the history too, thus
    // we skip it, but take it into initial tick count
    let ignored_tick_count = 1;
    let mut tick_count = ignored_tick_count;
    let mut cycle_count = Count::ZERO;
    for tick_history_entry in tick_history[ignored_tick_count..].iter() {
        // Once slowest reactive hardener finished last cycle, do not count this tick and break the
        // loop
        for item_history_entry in tick_history_entry.iter() {
            if item_history_entry.item_uid == slowest_item_uid {
                if item_history_entry.cycle_time_rounded == PValue::ZERO {
                    cycle_count += Count::ONE;
                }
                break;
            }
        }
        if cycle_count >= slowest_cycles {
            break;
        }
        tick_count += 1;
    }
    tick_count
}
