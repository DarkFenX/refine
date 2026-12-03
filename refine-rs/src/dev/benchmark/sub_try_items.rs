use rayon::prelude::*;

use crate::{
    FitId, ItemTypeId,
    dev::{DevBenchmarkCmd, SolCloner},
    trial::TryMaxCount,
    val::ValOptions,
};

#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
pub struct DevBenchmarkTryItemsCmd {
    fit_id: FitId,
    type_ids: Vec<ItemTypeId>,
    #[cfg_attr(feature = "serde", serde(default))]
    max_count: TryMaxCount,
    val_options: ValOptions,
    iterations: usize,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl DevBenchmarkTryItemsCmd {
    pub const fn new(
        fit_id: FitId,
        type_ids: Vec<ItemTypeId>,
        max_count: TryMaxCount,
        val_options: ValOptions,
        iterations: usize,
    ) -> Self {
        Self {
            fit_id,
            type_ids,
            max_count,
            val_options,
            iterations,
        }
    }
}
impl From<DevBenchmarkTryItemsCmd> for DevBenchmarkCmd {
    fn from(sub_cmd: DevBenchmarkTryItemsCmd) -> Self {
        DevBenchmarkCmd::TryItems(Box::new(sub_cmd))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Execution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl DevBenchmarkTryItemsCmd {
    pub(super) fn execute(self, core_sol: &mut rc::SolOwned) {
        let cloner = SolCloner::new(core_sol);
        let chunk_size = usize::max(
            100,
            (self.type_ids.len() as f64 / rayon::current_num_threads() as f64 / 16.0).ceil() as usize,
        );
        // with_max_len() ensures each chunk goes to a separate rayon worker
        self.type_ids.par_chunks(chunk_size).with_max_len(1).for_each(|chunk| {
            let mut inner_sol = cloner.lock().take();
            let mut inner_fit = inner_sol.get_fit(&self.fit_id).unwrap();
            inner_fit.benchmark_try_items(
                chunk,
                self.max_count,
                rc::TryItemAddStates::default(),
                &self.val_options,
                self.iterations,
            );
            cloner.lock().put(inner_sol);
        });
    }
}
