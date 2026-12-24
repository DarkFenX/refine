use crate::sol::SolCore;

impl SolCore {
    /// Run the closure with transaction recording paused, restoring the item ID counter after.
    ///
    /// The closure must leave the solar system as it was.
    pub(in crate::api::fit::opt_dmg) fn internal_with_unrecorded_changes<R>(
        &mut self,
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        let savepoint = self.internal_tx_savepoint();
        self.undo.pause();
        let item_id_counter = self.u_data.items.get_id_counter();
        self.reuse.merged_items_cache.clear();
        let result = f(self);
        self.u_data.items.set_id_counter(item_id_counter);
        self.undo.close(savepoint);
        result
    }
}
