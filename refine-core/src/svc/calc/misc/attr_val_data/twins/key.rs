use crate::{
    EffectMode,
    ud::{UData, UItem, UItemId},
};

/// Info about an item, packed into a key to help to find its twin groups, which share attributes
/// across all items.
///
/// Any mutation or incoming projection is not considered here, because having those rejects item
/// from being a twin candidate right away.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc::misc::attr_val_data) struct TwinKey {
    // Layout, highest-to-lowest:
    // - 32 bits: fit UID
    // - 32 bits: type AID
    basics: u64,
    // Layout, highest-to-lowest:
    // - 8 bits: twin kind (0 autocharge, 1 charge, 2 drone, 3 fighter, 4 module, 5 rig)
    // - 8 bits: state (0 ghost, 1 disabled, 2 offline, 3 online, 4 active, 5 overload)
    // - 1 bit: does item have "other" side which can modify subject item (charge for module, module
    //   for charge)
    // - 7 bits: unused
    // - 8 bits: "other" side state
    // - 32 bits: kind-specific data:
    //   - autocharge: unused
    //   - charge: module type AID
    //   - drone: unused
    //   - fighter: effective squad count
    //   - module: charge type AID if "other" bit is set, unused otherwise
    //   - rig: unused
    details: u64,
    // Layout, highest-to-lowest:
    // - 32 bits: effect modes of item itself, 2 bits per effect (0 full, 1 state, 2 run, 3 stop),
    //   sorted in adapted effect ID order
    // - 32 bits: effect modes of the "other" side which can modify the subject item (charge for
    //   module, module for charge)
    // Modes of effects past the 16th do not fit: an override on one of them, on the item or its
    // "other" side, leaves the item without twins.
    effect_modes: u64,
}
impl TwinKey {
    pub(super) fn try_make(u_data: &UData, item_uid: UItemId) -> Option<Self> {
        let item = u_data.items.get(item_uid);
        let basics = u64::from(item.get_fit_uid()?.into_raw()) << 32 | pack_type(item)?;
        let mut details = (TwinKind::try_from_item(item)? as u64) << 56 | (item.get_state() as u64) << 48;
        let mut effect_modes = pack_effect_modes(item)? << 32;
        if let Some(other_uid) = item.get_other_uid() {
            let other_item = u_data.items.get(other_uid);
            details |= 1 << 47 | (other_item.get_state() as u64) << 32 | pack_type(other_item)?;
            effect_modes |= pack_effect_modes(other_item)?;
        }
        if let UItem::Fighter(fighter) = item {
            details |= u64::from(fighter.get_count_effective()?.into_u32());
        }
        Some(Self {
            basics,
            details,
            effect_modes,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Basics
////////////////////////////////////////////////////////////////////////////////////////////////////
fn pack_type(item: &UItem) -> Option<u64> {
    // Mutations change base attribute values
    match item.get_mutation_data() {
        Some(..) => None,
        None => Some(u64::from(item.get_rendered_type_aid().into_i32().cast_unsigned())),
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Details
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) enum TwinKind {
    Autocharge,
    Charge,
    Drone,
    Fighter,
    Module,
    Rig,
}
impl TwinKind {
    pub(super) fn try_from_item(item: &UItem) -> Option<Self> {
        match item {
            UItem::Autocharge(..) => Some(Self::Autocharge),
            UItem::Charge(..) => Some(Self::Charge),
            UItem::Drone(..) => Some(Self::Drone),
            UItem::Fighter(..) => Some(Self::Fighter),
            UItem::Module(..) => Some(Self::Module),
            UItem::Rig(..) => Some(Self::Rig),
            _ => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Effect modes
////////////////////////////////////////////////////////////////////////////////////////////////////
#[inline(always)]
fn pack_effect_modes(item: &UItem) -> Option<u64> {
    match item.iter_effect_mode_overrides().len() {
        0 => Some(0),
        _ => pack_effect_mode_overrides(item),
    }
}
#[inline(never)]
fn pack_effect_mode_overrides(item: &UItem) -> Option<u64> {
    const MODE_BITS: u32 = 2;
    let mut packed = 0;
    if let Some(item_rib) = item.get_r_item_base() {
        for (index, &effect_rid) in item_rib.effect_rids.iter().enumerate() {
            let effect_mode = item.get_effect_mode_by_rid(effect_rid);
            if effect_mode != EffectMode::default() {
                // Fails if the type has too many effects
                packed |= (effect_mode as u32).checked_shl(MODE_BITS * index as u32)?;
            }
        }
    }
    Some(u64::from(packed))
}
