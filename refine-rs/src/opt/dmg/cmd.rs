use rayon::prelude::*;

use crate::{
    CountNz, FitId, ItemTypeId, PValue,
    ctl::AttrMutation,
    err::core::OptDmgError,
    opt::{FitOptDmgCandidateMutated, FitOptDmgResp},
    stats::{StatCritOptions, StatDmgItemKinds, StatRounding, StatTimeOptions},
    util::SolCloner,
};

#[cfg_attr(feature = "serde", cfg_eval, serde_with::serde_as, derive(serde::Deserialize))]
#[derive(Clone)]
pub struct FitOptDmgCmd {
    #[cfg_attr(feature = "serde", serde(default), serde_as(as = "serde_with::Map<_, _>"))]
    candidates_unlimited: Vec<(ItemTypeId, PValue)>,
    #[cfg_attr(feature = "serde", serde(default))]
    candidates_mutated: Vec<FitOptDmgCandidateMutated>,
    budget: PValue,
    #[cfg_attr(feature = "serde", serde(default))]
    fitting_rounding: StatRounding,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_item_kinds: StatDmgItemKinds,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_time: StatTimeOptions,
    #[cfg_attr(feature = "serde", serde(default))]
    stat_crits: StatCritOptions,
    #[cfg_attr(feature = "serde", serde(default))]
    thread_limit: Option<CountNz>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgCmd {
    pub const fn new(budget: PValue) -> Self {
        Self {
            candidates_unlimited: Vec::new(),
            candidates_mutated: Vec::new(),
            budget,
            fitting_rounding: StatRounding::default(),
            stat_item_kinds: StatDmgItemKinds::default(),
            stat_time: StatTimeOptions::default(),
            stat_crits: StatCritOptions::default(),
            thread_limit: None,
        }
    }
    /// Types of rigs and low slot modules which can be put into the free slots, any count of times,
    /// with their prices. The ones which are of no use are ignored.
    pub fn with_candidates_unlimited(
        mut self,
        candidates_unlimited: impl IntoIterator<Item = (ItemTypeId, PValue)>,
    ) -> Self {
        self.candidates_unlimited.extend(candidates_unlimited);
        self
    }
    /// Mutated modules which can be put into the free low slots once each. Picked ones are
    /// returned as indexes in this list.
    pub fn with_candidates_mutated(
        mut self,
        candidates_mutated: impl IntoIterator<Item = FitOptDmgCandidateMutated>,
    ) -> Self {
        self.candidates_mutated.extend(candidates_mutated);
        self
    }
    /// Which values of CPU and powergrid are used to check if everything fits, when refine thinks
    /// that there is no single correct value.
    ///
    /// With pessimistic ones, found items pass both optimistic and pessimistic validations.
    pub const fn with_fitting_rounding(mut self, fitting_rounding: StatRounding) -> Self {
        self.fitting_rounding = fitting_rounding;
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
    /// How many threads of the heavy threadpool can be used at most.
    ///
    /// Uses all threads if not specified.
    pub const fn with_thread_limit(mut self, thread_limit: CountNz) -> Self {
        self.thread_limit = Some(thread_limit);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl FitOptDmgCmd {
    pub(crate) fn execute(self, core_sol: &mut rc::SolOwned, fit_id: FitId) -> Result<FitOptDmgResp, OptDmgError> {
        let core_stat_options = rc::opt::OptDmgStatOptions::new()
            .with_item_kinds(self.stat_item_kinds)
            .with_time_options(self.stat_time)
            .with_crit_options(self.stat_crits);
        let candidates_unlimited: Vec<_> = self
            .candidates_unlimited
            .iter()
            .map(|&(type_id, price)| rc::opt::OptDmgCandidateUnlimited { type_id, price })
            .collect();
        // Holding mutex on sol - nothing can remove the fit before we get it here
        let candidates_mutated = convert_candidates_mutated(&self.candidates_mutated, core_sol.get_src());
        let plan = core_sol.get_fit(&fit_id).unwrap().plan_opt_dmg(
            &candidates_unlimited,
            &candidates_mutated,
            self.budget,
            self.fitting_rounding,
            &core_stat_options,
        )?;
        let search = plan.make_search();
        let thread_count = match plan.is_small() {
            true => 1,
            false => {
                let pool_threads = rayon::current_num_threads();
                (self.thread_limit).map_or(pool_threads, |limit| pool_threads.min(limit.into_usize()))
            }
        };
        match thread_count {
            // No need to clone sols
            1 => core_sol.get_fit(&fit_id).unwrap().run_opt_dmg(&search),
            _ => run_parallel(core_sol, &fit_id, &search, thread_count),
        }
        search.into_result().map(FitOptDmgResp::from_core)
    }
}

fn run_parallel(core_sol: &rc::SolOwned, fit_id: &FitId, search: &rc::opt::OptDmgSearch, thread_count: usize) {
    let cloner = SolCloner::new(core_sol);
    (0..thread_count)
        .into_par_iter()
        // Every worker goes to a separate rayon job
        .with_max_len(1)
        .for_each(|_| {
            let mut inner_sol = cloner.lock().take();
            inner_sol.get_fit(fit_id).unwrap().run_opt_dmg(search);
            cloner.lock().put(inner_sol);
        });
}

// Absolute values are converted into rolls with the source the sol uses
fn convert_candidates_mutated(
    candidates_mutated: &[FitOptDmgCandidateMutated],
    core_src: &rc::Src,
) -> Vec<rc::opt::OptDmgCandidateMutated> {
    candidates_mutated
        .iter()
        .map(|candidate| rc::opt::OptDmgCandidateMutated {
            base_type_id: candidate.base_type_id,
            mutator_type_id: candidate.mutator_type_id,
            rolls: candidate
                .attrs
                .iter()
                .filter_map(|&(attr_id, attr_mutation)| match attr_mutation {
                    AttrMutation::Roll(roll) => Some((attr_id, roll)),
                    AttrMutation::Absolute(value) => core_src
                        .get_mutated_attr_roll(candidate.base_type_id, candidate.mutator_type_id, attr_id, value)
                        .map(|roll| (attr_id, roll)),
                })
                .collect(),
            price: candidate.price,
        })
        .collect()
}
