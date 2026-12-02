use std::{
    borrow::Borrow,
    collections::{HashMap, hash_map::Entry},
    hash::{BuildHasher, Hash},
};

use super::set::Set;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Regular rustc hasher
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(crate) type RMap<K, V> = Map<K, V, rustc_hash::FxBuildHasher>;
impl<K, V> Default for RMap<K, V> {
    fn default() -> Self {
        Self {
            data: HashMap::default(),
        }
    }
}
impl<K, V> RMap<K, V> {
    pub(crate) fn new() -> Self {
        Self::default()
    }
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            data: HashMap::with_capacity_and_hasher(capacity, Default::default()),
        }
    }
}
impl<K, V> FromIterator<(K, V)> for RMap<K, V>
where
    K: Eq + Hash,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
    {
        Self {
            data: HashMap::from_iter(iter),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Const rustc hasher
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(crate) type CMap<K, V> = Map<K, V, rustc_hash::FxSeededState>;
const impl<K, V> Default for CMap<K, V> {
    fn default() -> Self {
        Self {
            data: HashMap::with_hasher(rustc_hash::FxSeededState::with_seed(0)),
        }
    }
}
impl<K, V> CMap<K, V> {
    /// Used only in adapted data deserialization
    #[cfg(feature = "serde-ad")]
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            data: HashMap::with_capacity_and_hasher(capacity, rustc_hash::FxSeededState::with_seed(0)),
        }
    }
}
impl<K, V> FromIterator<(K, V)> for CMap<K, V>
where
    K: Eq + Hash,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
    {
        let mut map = Self::default();
        map.data.extend(iter);
        map
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Generic
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone)]
pub(crate) struct Map<K, V, H> {
    data: HashMap<K, V, H>,
}
impl<K, V, H> Map<K, V, H>
where
    K: Eq + Hash,
    H: BuildHasher,
{
    pub(crate) fn with_hasher(hasher: H) -> Self {
        Self {
            data: HashMap::with_hasher(hasher),
        }
    }
    // View methods
    #[inline(always)]
    pub(crate) fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.data.get(key)
    }
    #[inline(always)]
    pub(crate) fn get_opt(&self, key: Option<K>) -> Option<&V> {
        key.and_then(|key| self.data.get(&key))
    }
    #[inline(always)]
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (&K, &V)> {
        self.data.iter()
    }
    #[inline(always)]
    pub(crate) fn keys(&self) -> impl ExactSizeIterator<Item = &K> {
        self.data.keys()
    }
    #[inline(always)]
    pub(crate) fn values(&self) -> impl ExactSizeIterator<Item = &V> {
        self.data.values()
    }
    #[inline(always)]
    pub(crate) fn contains_key(&self, key: &K) -> bool {
        self.data.contains_key(key)
    }
    #[inline(always)]
    pub(crate) fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    #[inline(always)]
    pub(crate) fn len(&self) -> usize {
        self.data.len()
    }
    pub(crate) fn capacity(&self) -> usize {
        self.data.capacity()
    }
    // Modification methods
    pub(crate) fn iter_mut(&mut self) -> impl ExactSizeIterator<Item = (&K, &mut V)> {
        self.data.iter_mut()
    }
    pub(crate) fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        self.data.entry(key)
    }
    pub(crate) fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.data.get_mut(key)
    }
    pub(crate) fn values_mut(&mut self) -> impl ExactSizeIterator<Item = &mut V> {
        self.data.values_mut()
    }
    pub(crate) fn insert(&mut self, key: K, val: V) -> Option<V> {
        self.data.insert(key, val)
    }
    pub(crate) fn extend<I>(&mut self, iter: I)
    where
        I: IntoIterator<Item = (K, V)>,
    {
        self.data.extend(iter)
    }
    pub(crate) fn remove(&mut self, key: &K) -> Option<V> {
        self.data.remove(key)
    }
    pub(crate) fn retain<F>(&mut self, func: F)
    where
        F: FnMut(&K, &mut V) -> bool,
    {
        self.data.retain(func)
    }
    pub(crate) fn drain(&mut self) -> impl ExactSizeIterator<Item = (K, V)> {
        self.data.drain()
    }
    pub(crate) fn clear(&mut self) {
        self.data.clear()
    }
    pub(crate) fn shrink_to_fit(&mut self) {
        self.data.shrink_to_fit()
    }
    // Consumption methods
    pub(crate) fn into_values(self) -> impl ExactSizeIterator<Item = V> {
        self.data.into_values()
    }
    // Set-alike view methods
    #[inline(always)]
    pub(crate) fn is_subset<H2>(&self, other: &Set<K, H2>) -> bool
    where
        H2: BuildHasher + Default,
    {
        // (Almost) copy of std::collections::HashSet::is_subset()
        match self.len() <= other.len() {
            true => self.keys().all(|v| other.contains(v)),
            false => false,
        }
    }
    #[inline(always)]
    pub(crate) fn difference<H2>(&self, other: &Set<K, H2>) -> impl Iterator<Item = (&K, &V)>
    where
        H2: BuildHasher + Default,
    {
        self.iter().filter(|(k, _)| !other.contains(k))
    }
}
impl<K, V, H> IntoIterator for Map<K, V, H> {
    type Item = (K, V);
    type IntoIter = std::collections::hash_map::IntoIter<K, V>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}
impl<K, V, H> PartialEq for Map<K, V, H>
where
    K: Eq + Hash,
    V: PartialEq,
    H: BuildHasher,
{
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
