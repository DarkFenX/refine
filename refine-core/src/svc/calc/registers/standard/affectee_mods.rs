use super::affectee_key::AffecteeKey;
use crate::{
    rd::RAttrId,
    svc::calc::CtxModKey,
    util::{RMapRSet, SDenseDefault},
};

/// Modifiers by what they affect.
#[derive(Clone)]
pub(super) struct AffecteeMods<K> {
    data: RMapRSet<K, CtxModKey>,
    // Attributes which had modifiers here since the last reset. Most of attributes never have them,
    // and it is cheaper to check it than to look for modifiers
    known_attrs: SDenseDefault<RAttrId, bool>,
}
impl<K> AffecteeMods<K> {
    pub(super) fn new() -> Self {
        Self {
            data: RMapRSet::new(),
            known_attrs: SDenseDefault::new(false),
        }
    }
}
impl<K> AffecteeMods<K>
where
    K: AffecteeKey,
{
    // Query methods
    /// Tells if there can be modifiers for an attribute. Methods which take a key check it on their
    /// own, so it is useful only to skip several of them at once.
    #[inline(always)]
    pub(super) fn is_attr_known(&self, attr_rid: RAttrId) -> bool {
        self.known_attrs.try_get(attr_rid).is_some_and(|v| *v)
    }
    #[inline(always)]
    pub(super) fn extend_ckeys(&self, ckeys: &mut Vec<CtxModKey>, key: &K) {
        if self.is_attr_known(key.get_attr_rid()) {
            ckeys.extend(self.data.get(key).copied());
        }
    }
    #[inline(always)]
    pub(super) fn contains_key(&self, key: &K) -> bool {
        self.is_attr_known(key.get_attr_rid()) && self.data.contains_key(key)
    }
    pub(super) fn iter(&self) -> impl ExactSizeIterator<Item = (&K, impl ExactSizeIterator<Item = &CtxModKey>)> {
        self.data.iter()
    }
    // Modification methods
    pub(super) fn add_entry(&mut self, key: K, ckey: CtxModKey) {
        *self.known_attrs.get_mut(key.get_attr_rid()) = true;
        self.data.add_entry(key, ckey);
    }
    pub(super) fn remove_entry(&mut self, key: K, ckey: &CtxModKey) {
        self.data.remove_entry(key, ckey);
    }
    /// Forget known attributes and free their memory.
    ///
    /// Has to be called only when there are no modifiers.
    pub(super) fn reset_known_attrs(&mut self) {
        self.known_attrs = SDenseDefault::new(false);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::dbg::DebugResult;

    impl<K> AffecteeMods<K>
    where
        K: AffecteeKey,
    {
        pub(in crate::svc::calc::registers::standard) fn known_attrs_consistency_check(&self) -> DebugResult {
            match self.data.keys().all(|key| self.is_attr_known(key.get_attr_rid())) {
                true => Ok(()),
                false => Err(Default::default()),
            }
        }
    }
}
