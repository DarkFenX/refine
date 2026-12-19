use crate::OrderedPos;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Defines how an ordered item (module, rig, service) is added.
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "mode", content = "pos", rename_all = "snake_case")
)]
#[derive(Copy, Clone)]
pub enum AddMode {
    /// Add after the last item.
    Append,
    /// Add to first free position.
    Equip,
    /// Add to specific position, shifting items on this position and after it to the right.
    Insert(OrderedPos),
    /// Add to specific position, replacing item if position is taken.
    Replace(OrderedPos),
}

/// Defines how an ordered item is moved.
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "mode", content = "pos", rename_all = "snake_case")
)]
#[derive(Copy, Clone)]
pub enum MoveMode {
    /// Takes an item and moves it to new position, shifting items between original and target
    /// positions.
    Shift(OrderedPos),
    /// Swaps with specific position, which can have another item. Does not affect other items
    /// (besides the one being moved, and the one possibly at target location).
    Swap(OrderedPos),
}

/// Defines how an ordered item is removed.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone)]
pub enum RemoveMode {
    /// Shift all items after the item being removed to the left.
    Remove,
    /// Just free up item's place without shifting anything.
    Free,
}
