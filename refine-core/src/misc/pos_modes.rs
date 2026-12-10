use crate::RackPos;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Defines how an item is added to its (ordered) rack.
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "mode", content = "pos", rename_all = "snake_case")
)]
#[derive(Copy, Clone)]
pub enum AddMode {
    /// Add to the end of a rack.
    Append,
    /// Add to first free position of a rack.
    Equip,
    /// Add to specific position, shifting items on this position and after it to the right.
    Insert(RackPos),
    /// Add to specific position, replacing item if position is taken.
    Replace(RackPos),
}

/// Defines how an item is moved within its rack.
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "mode", content = "pos", rename_all = "snake_case")
)]
#[derive(Copy, Clone)]
pub enum MoveMode {
    /// Takes an item and moves it to new position, shifting items between original and target
    /// positions.
    Shift(RackPos),
    /// Swaps with specific position, which can have another item. Does not affect other items
    /// (besides the one being moved, and the one possibly at target location).
    Swap(RackPos),
}

/// Defines how an item is removed from its rack.
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(rename_all = "snake_case"))]
#[derive(Copy, Clone)]
pub enum RemoveMode {
    /// Shift all items after the item being removed to the left.
    Remove,
    /// Just free up item's place without shifting anything.
    Free,
}
