use crate::{
    rd::RAttrId,
    svc::{AttrSpec, calc::CtxModKey},
    ud::UItemId,
    util::{RMapRSet, SDenseDefault},
};

/// Modifiers which rely on an item-attribute pair value, by attribute first.
#[derive(Clone)]
pub(super) struct AffectorMods {
    data: SDenseDefault<RAttrId, RMapRSet<UItemId, CtxModKey>>,
    empty: RMapRSet<UItemId, CtxModKey>,
}
impl AffectorMods {
    pub(super) fn new() -> Self {
        Self {
            data: SDenseDefault::new(RMapRSet::new()),
            empty: RMapRSet::new(),
        }
    }
    // Query methods
    pub(super) fn get(&self, aspec: AttrSpec) -> impl ExactSizeIterator<Item = &CtxModKey> {
        self.data
            .try_get(aspec.attr_rid)
            .unwrap_or(&self.empty)
            .get(&aspec.item_uid)
    }
    /// Tells if an attribute affects something, without checking specific item.
    #[inline(always)]
    pub(super) fn is_attr_known(&self, attr_rid: RAttrId) -> bool {
        self.data.try_get(attr_rid).is_some_and(|v| !v.is_empty())
    }
    // Modification methods
    pub(super) fn add_entry(&mut self, aspec: AttrSpec, ckey: CtxModKey) {
        self.data.get_mut(aspec.attr_rid).add_entry(aspec.item_uid, ckey);
    }
    pub(super) fn remove_entry(&mut self, aspec: AttrSpec, ckey: &CtxModKey) {
        self.data.get_mut(aspec.attr_rid).remove_entry(aspec.item_uid, ckey);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, svc::calc::registers::RawModStorage, ud::UData};

    impl AffectorMods {
        pub(in crate::svc::calc::registers::standard) fn consistency_check(
            &self,
            u_data: &UData,
            rmods: &RawModStorage,
        ) -> DebugResult {
            if !self.empty.is_empty() {
                return Err(Default::default());
            }
            for (attr_rid, attr_mods) in self.data.iter() {
                for (&item_uid, ckeys) in attr_mods.iter() {
                    // Resist attribute of a projectee can be here, which does not have to be loaded
                    AttrSpec::new(item_uid, attr_rid).consistency_check(u_data, false)?;
                    for ckey in ckeys {
                        ckey.consistency_check(u_data, rmods)?;
                    }
                }
            }
            Ok(())
        }
    }
}
