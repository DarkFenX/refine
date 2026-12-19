use crate::{
    AddMode, MoveMode, OrderedPos, RemoveMode,
    ud::{UItemId, UItemVec, UItemVecShiftDir, UItems},
};

/// Position a new item takes.
///
/// None when there is no room for the new item.
pub(in crate::api) fn get_ordered_add_pos(u_ordered: &UItemVec, pos_mode: AddMode) -> Option<OrderedPos> {
    match pos_mode {
        // Add after the last item
        AddMode::Append => u_ordered.get_append_pos(),
        // Take first spare position
        AddMode::Equip => u_ordered.get_equip_pos(),
        AddMode::Insert(pos) => u_ordered.can_insert().then_some(pos),
        AddMode::Replace(pos) => Some(pos),
    }
}

/// Removal mode which undoes addition of an item.
pub(in crate::api) fn get_ordered_add_undo_mode(pos_mode: AddMode) -> RemoveMode {
    match pos_mode {
        // Inserted item shifted other items, so it has to shift them back when removed
        AddMode::Insert(..) => RemoveMode::Remove,
        AddMode::Append | AddMode::Equip | AddMode::Replace(..) => RemoveMode::Free,
    }
}

/// Puts new item among ordered items.
///
/// An item which is being replaced has to be gone by this time.
pub(in crate::api) fn add_to_ordered(
    u_ordered: &mut UItemVec,
    u_items: &mut UItems,
    item_uid: UItemId,
    pos: OrderedPos,
    pos_mode: AddMode,
) {
    match pos_mode {
        AddMode::Append | AddMode::Equip | AddMode::Replace(..) => u_ordered.place(pos, item_uid),
        // Insert at specified position, shifting other items to the right
        AddMode::Insert(..) => shift_items(u_items, u_ordered.insert(pos, item_uid), UItemVecShiftDir::Right),
    }
}

/// Puts removed item back to the position it was removed from.
pub(in crate::api) fn return_to_ordered(
    u_ordered: &mut UItemVec,
    u_items: &mut UItems,
    item_uid: UItemId,
    pos: OrderedPos,
    pos_mode: RemoveMode,
) {
    match pos_mode {
        RemoveMode::Free => u_ordered.place(pos, item_uid),
        RemoveMode::Remove => shift_items(u_items, u_ordered.insert(pos, item_uid), UItemVecShiftDir::Right),
    }
}

pub(in crate::api) fn remove_from_ordered(
    u_ordered: &mut UItemVec,
    u_items: &mut UItems,
    pos: OrderedPos,
    pos_mode: RemoveMode,
) {
    match pos_mode {
        RemoveMode::Free => u_ordered.free(pos),
        RemoveMode::Remove => shift_items(u_items, u_ordered.remove(pos), UItemVecShiftDir::Left),
    }
}

/// Returns move mode which undoes the move.
///
/// None when the item is on requested position already.
pub(in crate::api) fn move_within_ordered(
    u_ordered: &mut UItemVec,
    u_items: &mut UItems,
    item_uid: UItemId,
    pos_mode: MoveMode,
) -> Option<MoveMode> {
    let item_pos = u_items.get_mut(item_uid).get_ordered_pos_mut().unwrap();
    let init_pos = *item_pos;
    match pos_mode {
        MoveMode::Shift(tgt_pos) => {
            if init_pos == tgt_pos {
                return None;
            }
            *item_pos = tgt_pos;
            if let Some((shift_item_uids, shift_dir)) = u_ordered.shift(init_pos, tgt_pos) {
                shift_items(u_items, shift_item_uids, shift_dir);
            }
            Some(MoveMode::Shift(init_pos))
        }
        MoveMode::Swap(tgt_pos) => {
            if init_pos == tgt_pos {
                return None;
            }
            *item_pos = tgt_pos;
            if let Some(tgt_item_uid) = u_ordered.swap(init_pos, tgt_pos) {
                *u_items.get_mut(tgt_item_uid).get_ordered_pos_mut().unwrap() = init_pos;
            }
            Some(MoveMode::Swap(init_pos))
        }
    }
}

fn shift_items<I>(u_items: &mut UItems, item_uids: I, dir: UItemVecShiftDir)
where
    I: Iterator<Item = UItemId>,
{
    for item_uid in item_uids {
        let pos = u_items.get_mut(item_uid).get_ordered_pos_mut().unwrap();
        *pos = match dir {
            UItemVecShiftDir::Left => pos.dec_unchecked(),
            UItemVecShiftDir::Right => pos.inc_unchecked(),
        };
    }
}
