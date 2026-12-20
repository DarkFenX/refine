use rayon::prelude::*;

use crate::{
    Count, FitId, ItemId, ItemTypeId, PValue,
    err::core::OptDmgPlanError,
    opt::FitOptDmgResp,
    stats::{StatCritOptions, StatDmgItemKinds, StatTimeOptions},
    util::SolCloner,
    val::ValOptions,
};

#[cfg_attr(feature = "serde", cfg_eval, serde_with::serde_as, derive(serde::Deserialize))]
#[derive(Clone)]
pub struct FitOptDmgCmd {
    #[cfg_attr(feature = "serde", serde_as(as = "serde_with::Map<_, _>"))]
    candidates: Vec<(ItemTypeId, PValue)>,
    #[cfg_attr(feature = "serde", serde(default))]
    slot_limit: Option<Count>,
    budget: PValue,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_item_kinds: StatDmgItemKinds,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_time: StatTimeOptions,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_crits: StatCritOptions,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_projectee_item_id: Option<ItemId>,
    #[cfg_attr(feature = "serde", serde(default))]
    val_options: ValOptions,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgCmd {
    pub const fn new(budget: PValue) -> Self {
        Self {
            candidates: Vec::new(),
            slot_limit: None,
            budget,
            stat_item_kinds: StatDmgItemKinds::default(),
            stat_time: StatTimeOptions::default(),
            stat_crits: StatCritOptions::default(),
            stat_projectee_item_id: None,
            val_options: ValOptions::new(false),
        }
    }
    /// Module types which can be put into the free low slots, any count of times, with their
    /// prices.
    pub fn with_candidates(mut self, candidates: impl IntoIterator<Item = (ItemTypeId, PValue)>) -> Self {
        self.candidates.extend(candidates);
        self
    }
    /// By default, all free low slots are filled.
    pub const fn with_slot_limit(mut self, slot_limit: Count) -> Self {
        self.slot_limit = Some(slot_limit);
        self
    }
    pub const fn with_stat_item_kinds(mut self, stat_item_kinds: StatDmgItemKinds) -> Self {
        self.stat_item_kinds = stat_item_kinds;
        self
    }
    pub const fn with_stat_time(mut self, stat_time: StatTimeOptions) -> Self {
        self.stat_time = stat_time;
        self
    }
    pub const fn with_stat_crits(mut self, stat_crits: StatCritOptions) -> Self {
        self.stat_crits = stat_crits;
        self
    }
    /// DPS applied to this item is maximized instead of raw DPS.
    pub const fn with_stat_projectee_item_id(mut self, stat_projectee_item_id: ItemId) -> Self {
        self.stat_projectee_item_id = Some(stat_projectee_item_id);
        self
    }
    pub fn with_val_options(mut self, val_options: ValOptions) -> Self {
        self.val_options = val_options;
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgCmd {
    pub(crate) fn execute(self, core_sol: &mut rc::SolOwned, fit_id: FitId) -> Result<FitOptDmgResp, OptDmgPlanError> {
        let mut core_options = rc::opt::OptDmgOptions::new()
            .with_budget(self.budget)
            .with_item_kinds(self.stat_item_kinds)
            .with_time_options(self.stat_time)
            .with_crit_options(self.stat_crits)
            .with_projectee_item_id(self.stat_projectee_item_id);
        if let Some(slot_limit) = self.slot_limit {
            core_options = core_options.with_slot_limit(slot_limit);
        }
        let candidates: Vec<_> = self
            .candidates
            .iter()
            .map(|&(type_id, price)| rc::opt::OptDmgCandidate { type_id, price })
            .collect();
        // Holding mutex on sol - nothing can remove the fit before we get it here
        let plan = core_sol
            .get_fit(&fit_id)
            .unwrap()
            .plan_opt_dmg(&candidates, &core_options, &self.val_options)?;
        let count = plan.get_combination_count();
        // 8 chunks per worker thread
        let chunk_size = count.div_ceil(rayon::current_num_threads() as u64 * 8).max(1000);
        let best = match count <= chunk_size {
            // Do not clone sols for small requests
            true => core_sol.get_fit(&fit_id).unwrap().run_opt_dmg(&plan, 0..count).ok(),
            false => {
                let cloner = SolCloner::new(core_sol);
                // Chunk count is about threads times chunks per thread, small enough for any usize
                (0..count.div_ceil(chunk_size) as usize)
                    .into_par_iter()
                    // Every chunk goes to a separate rayon job
                    .with_max_len(1)
                    .filter_map(|chunk| {
                        let start = chunk as u64 * chunk_size;
                        let mut inner_sol = cloner.lock().take();
                        let result = inner_sol
                            .get_fit(&fit_id)
                            .unwrap()
                            .run_opt_dmg(&plan, start..(start + chunk_size).min(count))
                            .ok();
                        cloner.lock().put(inner_sol);
                        result
                    })
                    .reduce_with(|best, result| match result.is_better_than(&best) {
                        true => result,
                        false => best,
                    })
            }
        };
        // The plan checked that the fit passes validation, and the first combination leaves the
        // free slots empty, so some chunk always has a valid combination
        let best = best.ok_or(OptDmgPlanError::FitFailsValidation)?;
        Ok(FitOptDmgResp::from_core(best))
    }
}
