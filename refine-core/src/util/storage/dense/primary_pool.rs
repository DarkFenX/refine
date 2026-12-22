use crate::util::storage::DenseId;

/// Primary dense storage which keeps values of released entries, to use them again.
#[derive(Clone)]
pub(crate) struct PDensePool<I, V> {
    data: Vec<V>,
    released_ids: Vec<I>,
}
impl<I, V> PDensePool<I, V>
where
    I: DenseId,
{
    pub(crate) fn new() -> Self {
        Self {
            data: Vec::new(),
            released_ids: Vec::new(),
        }
    }
    /// Doesn't check if the entry is released.
    #[inline(always)]
    pub(crate) fn get(&self, id: I) -> Option<&V> {
        self.data.get(id.index())
    }
    #[inline(always)]
    pub(crate) fn get_mut(&mut self, id: I) -> Option<&mut V> {
        self.data.get_mut(id.index())
    }
    pub(crate) fn get_two_mut(&mut self, id1: I, id2: I) -> Option<(&mut V, &mut V)> {
        let [value1, value2] = self.data.get_disjoint_mut([id1.index(), id2.index()]).ok()?;
        Some((value1, value2))
    }
    /// Returns ID of a released entry, or of a new one with default value.
    pub(crate) fn acquire(&mut self) -> I
    where
        V: Default,
    {
        match self.released_ids.pop() {
            Some(id) => id,
            None => {
                self.data.push(V::default());
                I::new(self.data.len() - 1)
            }
        }
    }
    /// Value has to be made fit for the next use before that.
    pub(crate) fn release(&mut self, id: I) {
        self.released_ids.push(id);
    }
}
