use std::hint::black_box;

use itertools::Itertools;

use crate::{Fit, ItemTypeId, TryItemAddStates, TryMaxCount, svc::vast::ValOptionsInt, val::ValOptions};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    pub fn benchmark_try_items(
        &mut self,
        type_ids: &[ItemTypeId],
        max_count: TryMaxCount,
        add_states: TryItemAddStates,
        val_options: &ValOptions,
        iterations: usize,
    ) {
        let type_aids = type_ids.iter().map(|v| v.into_aid()).collect_vec();
        let max_count = max_count.into_count();
        let int_val_options = ValOptionsInt::from_pub(val_options, self.sol);
        for _ in 0..iterations {
            black_box(
                self.sol
                    .internal_fit_try_items(self.uid, &type_aids, max_count, add_states, &int_val_options),
            );
        }
    }
}
