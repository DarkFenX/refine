use crate::ItemId;

/// Failure details of a validation which can list items failing it.
pub trait ValFailItemIterator {
    /// Items which fail the validation; items passed as known failures are not among them.
    fn iter_item_ids(&self) -> impl ExactSizeIterator<Item = ItemId>;
}
