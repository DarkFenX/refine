use std::hash::Hash;

use crate::{
    CmdResps,
    misc::{BrResolveFallible, BrResolveInfallible},
    util::RMap,
};

#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(transparent))]
#[derive(Clone)]
pub(crate) struct AssignCompact<K, V> {
    groups: Vec<(V, Vec<K>)>,
}
const impl<K, V> Default for AssignCompact<K, V> {
    fn default() -> Self {
        Self { groups: Vec::new() }
    }
}
impl<K, V> AssignCompact<K, V> {
    pub(crate) fn add(&mut self, value: V, keys: impl IntoIterator<Item = K>) {
        self.groups.push((value, keys.into_iter().collect()))
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }
    pub(crate) fn len(&self) -> usize {
        self.groups.len()
    }
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = &(V, Vec<K>)> {
        self.groups.iter()
    }
}
impl<K, V> IntoIterator for AssignCompact<K, V> {
    type Item = (V, Vec<K>);
    type IntoIter = std::vec::IntoIter<(V, Vec<K>)>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.into_iter()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<K1, K2, V> AssignCompact<K1, V>
where
    K1: BrResolveFallible<Target = K2>,
{
    pub(crate) fn br_resolve(self, cmd_resps: &CmdResps) -> AssignCompact<K2, V> {
        self.br_resolve_with(cmd_resps, |value| value)
    }
    pub(crate) fn br_resolve_with_values<V2>(self, cmd_resps: &CmdResps) -> AssignCompact<K2, V2>
    where
        V: BrResolveInfallible<Target = V2>,
    {
        self.br_resolve_with(cmd_resps, |value| value.br_resolve_infallible(cmd_resps))
    }
    fn br_resolve_with<V2, M>(self, cmd_resps: &CmdResps, value_mapper: M) -> AssignCompact<K2, V2>
    where
        M: Fn(V) -> V2,
    {
        let mut groups = Vec::with_capacity(self.groups.len());
        for (value, keys) in self.groups.into_iter() {
            let value = value_mapper(value);
            // Silently skip keys which cannot be resolved
            let keys = keys
                .into_iter()
                .filter_map(|key| key.br_resolve_fallible(cmd_resps).ok())
                .collect::<Vec<_>>();
            if !keys.is_empty() {
                groups.push((value, keys))
            }
        }
        AssignCompact { groups }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<K, V> AssignCompact<K, V>
where
    K: Eq + Hash,
    V: Copy,
{
    /// When a key is met more than once, the last value assigned to it is taken.
    pub(crate) fn into_map(self) -> RMap<K, V> {
        let mut map =
            RMap::with_capacity_and_hasher(self.groups.iter().map(|(_, keys)| keys.len()).sum(), Default::default());
        for (value, keys) in self.groups.into_iter() {
            map.extend(keys.into_iter().map(|key| (key, value)));
        }
        map
    }
}
