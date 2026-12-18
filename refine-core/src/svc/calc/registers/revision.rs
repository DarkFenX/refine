use crate::{
    svc::calc::{CtxItemModifier, ItemAddRemoveReviser, ModContext, RawModId},
    util::RSet,
};

/// Intended to hold modifiers which need special handling, e.g. custom AAR modifiers.
///
/// Only modifiers of items need it, and they are kept by modifier ID and context.
#[derive(Clone)]
pub(in crate::svc::calc) struct RevisionRegister {
    // Item add/remove revisers are kept per kind, since a kind reacts to some item kinds only
    item_add_remove_aar_paste: RSet<(RawModId, ModContext)>,
    item_add_remove_missile_flight_time: RSet<(RawModId, ModContext)>,
}
impl RevisionRegister {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            item_add_remove_aar_paste: RSet::new(),
            item_add_remove_missile_flight_time: RSet::new(),
        }
    }
    // Query methods
    pub(in crate::svc::calc) fn iter_revs_on_item_add_remove(
        &self,
        reviser: ItemAddRemoveReviser,
    ) -> impl ExactSizeIterator<Item = &(RawModId, ModContext)> {
        self.get_item_add_remove(reviser).iter()
    }
    // Modification methods
    pub(in crate::svc::calc) fn reg_mod(&mut self, rmod_id: RawModId, cmod: &CtxItemModifier) {
        if let Some(reviser) = cmod.rmod.get_item_add_remove_reviser() {
            self.get_item_add_remove_mut(reviser).insert((rmod_id, cmod.ctx));
        }
    }
    pub(in crate::svc::calc) fn unreg_mod(&mut self, rmod_id: RawModId, cmod: &CtxItemModifier) {
        if let Some(reviser) = cmod.rmod.get_item_add_remove_reviser() {
            self.get_item_add_remove_mut(reviser).remove(&(rmod_id, cmod.ctx));
        }
    }
    // Private methods
    fn get_item_add_remove(&self, reviser: ItemAddRemoveReviser) -> &RSet<(RawModId, ModContext)> {
        match reviser {
            ItemAddRemoveReviser::AarPaste => &self.item_add_remove_aar_paste,
            ItemAddRemoveReviser::MissileFlightTime => &self.item_add_remove_missile_flight_time,
        }
    }
    fn get_item_add_remove_mut(&mut self, reviser: ItemAddRemoveReviser) -> &mut RSet<(RawModId, ModContext)> {
        match reviser {
            ItemAddRemoveReviser::AarPaste => &mut self.item_add_remove_aar_paste,
            ItemAddRemoveReviser::MissileFlightTime => &mut self.item_add_remove_missile_flight_time,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{
        dbg::DebugResult,
        svc::calc::{CtxModKey, registers::RawModStorage},
        ud::UData,
    };

    impl RevisionRegister {
        pub(in crate::svc::calc) fn consistency_check(&self, u_data: &UData, rmods: &RawModStorage) -> DebugResult {
            for reviser in ItemAddRemoveReviser::ALL {
                for &(rmod_id, ctx) in self.get_item_add_remove(reviser).iter() {
                    CtxModKey::Item(rmod_id, ctx).consistency_check(u_data, rmods)?;
                }
            }
            Ok(())
        }
    }
}
