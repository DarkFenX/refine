use super::merged_items::MergedItems;

/// Merged items, for each kind of processing.
///
/// Lists are valid only while items stay the same, except for their attribute values.
pub(crate) struct MergedItemsCache {
    pub(in crate::svc::vast) dmg_normal: MergedItems,
}
impl MergedItemsCache {
    pub(crate) fn new() -> Self {
        Self {
            dmg_normal: MergedItems::new(),
        }
    }
    /// Has to be called when items are added, removed or replaced, or when their states or settings
    /// change. Allocated memory is kept.
    pub(crate) fn clear(&mut self) {
        self.dmg_normal.clear();
    }
}
