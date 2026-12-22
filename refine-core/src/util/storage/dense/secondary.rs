use cranelift_entity::SecondaryMap;

use crate::util::storage::DenseId;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Regular version
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone)]
pub(crate) struct SDense<I, V>
where
    I: DenseId,
    V: Clone,
{
    data: SecondaryMap<I, Option<V>>,
}
impl<I, V> SDense<I, V>
where
    I: DenseId,
    V: Clone,
{
    pub(crate) fn new() -> Self {
        Self {
            data: SecondaryMap::new(),
        }
    }
    #[inline(always)]
    pub(crate) fn get(&self, id: I) -> Option<&V> {
        self.data.get(id).and_then(|v| v.as_ref())
    }
    pub(crate) fn get_mut(&mut self, id: I) -> Option<&mut V> {
        self.data.get_mut(id).and_then(|v| v.as_mut())
    }
    #[cfg(feature = "dev")]
    #[inline(always)]
    pub(crate) fn iter(&self) -> impl Iterator<Item = (I, &V)> {
        self.data
            .iter()
            .filter_map(|(id, value)| value.as_ref().map(|v| (id, v)))
    }
    pub(crate) fn insert(&mut self, id: I, value: V) {
        self.data.insert(id, Some(value));
    }
    pub(crate) fn remove(&mut self, id: I) {
        self.data.remove(id);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Default version - stores values as they are, and IDs which have nothing set hold the default
// value. Cheaper than optional values, when there is a value which can stand for "nothing"
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone)]
pub(crate) struct SDenseDefault<I, V>
where
    I: DenseId,
    V: Clone,
{
    data: Vec<V>,
    default: V,
    phantom: std::marker::PhantomData<I>,
}
impl<I, V> SDenseDefault<I, V>
where
    I: DenseId,
    V: Clone,
{
    pub(crate) fn new(default: V) -> Self {
        Self {
            data: Vec::new(),
            default,
            phantom: std::marker::PhantomData,
        }
    }
    #[inline(always)]
    pub(crate) fn get(&self, id: I) -> &V {
        match self.data.get(id.index()) {
            Some(value) => value,
            None => self.get_default(),
        }
    }
    /// Returns nothing for IDs past the end of the storage. Cheaper than the default value where
    /// such IDs are read often.
    #[inline(always)]
    pub(crate) fn try_get(&self, id: I) -> Option<&V> {
        self.data.get(id.index())
    }
    /// Grows the storage when the ID is past its end.
    #[inline(always)]
    pub(crate) fn get_mut(&mut self, id: I) -> &mut V {
        self.grow_to(id);
        &mut self.data[id.index()]
    }
    /// Grows the storage to hold the ID, so that reads of it do not need the default value.
    #[inline(always)]
    pub(crate) fn grow_to(&mut self, id: I) {
        let index = id.index();
        if index >= self.data.len() {
            self.grow(index);
        }
    }
    /// Returns the value, leaving the default one in its place.
    pub(crate) fn take(&mut self, id: I) -> V {
        match self.data.get_mut(id.index()) {
            Some(value) => std::mem::replace(value, self.default.clone()),
            None => self.default.clone(),
        }
    }
    #[cfg(feature = "dev")]
    pub(crate) fn iter(&self) -> impl Iterator<Item = (I, &V)> {
        self.data
            .iter()
            .enumerate()
            .map(|(index, value)| (I::new(index), value))
    }
    // Private methods
    // Out of line, so that reads branch instead of choosing between two addresses
    #[cold]
    #[inline(never)]
    fn get_default(&self) -> &V {
        &self.default
    }
    #[cold]
    #[inline(never)]
    fn grow(&mut self, index: usize) {
        self.data.resize(index + 1, self.default.clone());
    }
}
