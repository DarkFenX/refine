use std::hash::Hash;

use crate::util::{DenseId, LibDefault, LibGetId, LibIncrement, LibNamed, PDenseRm, RMap};

pub(crate) struct UEntityContainer<T, ExtId, IntId, Err> {
    counter: ExtId,
    data: PDenseRm<IntId, T>,
    ext_id_to_int_id: RMap<ExtId, IntId>,
    // Entities which are kept in storage while unmapped
    detached: Vec<IntId>,
    phantom: std::marker::PhantomData<Err>,
}
impl<T, ExtId, IntId, Err> UEntityContainer<T, ExtId, IntId, Err>
where
    T: LibGetId<ExtId> + LibNamed,
    IntId: DenseId,
    ExtId: Copy + Eq + Hash + LibDefault + LibIncrement,
    Err: From<ExtId>,
{
    pub(in crate::ud) fn new(capacity: usize) -> Self {
        Self {
            counter: ExtId::lib_default(),
            data: PDenseRm::with_capacity(capacity),
            ext_id_to_int_id: RMap::with_capacity(capacity),
            detached: Vec::new(),
            phantom: std::marker::PhantomData,
        }
    }
    pub(crate) fn alloc_id(&mut self) -> ExtId {
        self.alloc_id_excluding(|_| false)
    }
    pub(crate) fn alloc_id_excluding<F>(&mut self, is_taken_elsewhere: F) -> ExtId
    where
        F: Fn(&ExtId) -> bool,
    {
        let start = self.counter;
        while self.ext_id_to_int_id.contains_key(&self.counter) || is_taken_elsewhere(&self.counter) {
            self.counter.lib_increment();
            if start == self.counter {
                panic!("ran out of {} ID space", T::lib_get_name());
            }
        }
        let ext_id = self.counter;
        self.counter.lib_increment();
        ext_id
    }
    pub(crate) fn add(&mut self, entity: T) -> IntId {
        let ext_id = entity.lib_get_id();
        let int_id = self.data.insert(entity);
        self.ext_id_to_int_id.insert(ext_id, int_id);
        int_id
    }
    #[inline(always)]
    pub(crate) fn get_int_id_by_ext_id(&self, ext_id: &ExtId) -> Option<IntId> {
        self.ext_id_to_int_id.get(ext_id).copied()
    }
    #[inline(always)]
    pub(crate) fn get_int_id_by_ext_id_err(&self, ext_id: &ExtId) -> Result<IntId, Err> {
        match self.ext_id_to_int_id.get(ext_id) {
            Some(&int_id) => Ok(int_id),
            None => Err(Err::from(*ext_id)),
        }
    }
    #[inline(always)]
    pub(crate) fn get_ext_id_by_int_id(&self, int_id: IntId) -> ExtId {
        self.get(int_id).lib_get_id()
    }
    #[inline(always)]
    pub(crate) fn get(&self, int_id: IntId) -> &T {
        // Internal IDs are supposed to be valid throughout whole lib, so just unwrap
        self.data.get(int_id).unwrap()
    }
    pub(crate) fn get_mut(&mut self, int_id: IntId) -> &mut T {
        // Internal IDs are supposed to be valid throughout whole lib, so just unwrap
        self.data.get_mut(int_id).unwrap()
    }
    pub(crate) fn remove(&mut self, int_id: IntId) -> T {
        // Internal IDs are supposed to be valid throughout whole lib, so use non-try removal
        let entity = self.data.remove(int_id);
        self.ext_id_to_int_id.remove(&entity.lib_get_id());
        entity
    }
    #[inline(always)]
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (IntId, &T)> {
        self.ext_id_to_int_id
            .values()
            .map(|&int_id| (int_id, self.data.get(int_id).unwrap()))
    }
    #[inline(always)]
    pub(crate) fn keys(&self) -> impl ExactSizeIterator<Item = IntId> {
        self.ext_id_to_int_id.values().copied()
    }
    pub(crate) fn values_mut(&mut self) -> impl ExactSizeIterator<Item = &mut T> {
        self.data.iter_mut().map(|(_, entity)| entity)
    }
    #[inline(always)]
    pub(crate) fn len(&self) -> usize {
        self.data.len()
    }
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Undo support
    ////////////////////////////////////////////////////////////////////////////////////////////////
    pub(crate) fn detach(&mut self, int_id: IntId) {
        let ext_id = self.get(int_id).lib_get_id();
        self.ext_id_to_int_id.remove(&ext_id);
        self.detached.push(int_id);
    }
    pub(crate) fn reattach(&mut self, int_id: IntId) {
        let ext_id = self.get(int_id).lib_get_id();
        self.ext_id_to_int_id.insert(ext_id, int_id);
        // Rollback reattaches in reverse order of detaching, so the entity is normally the last
        // one; only sub-items of one parent can come in a different order
        let pos = self.detached.iter().rposition(|&v| v == int_id).unwrap();
        self.detached.swap_remove(pos);
    }
    #[inline(always)]
    pub(crate) fn has_detached(&self) -> bool {
        !self.detached.is_empty()
    }
    pub(crate) fn evict_detached(&mut self) {
        while let Some(int_id) = self.detached.pop() {
            self.data.remove(int_id);
        }
    }
    #[inline(always)]
    pub(crate) fn get_id_counter(&self) -> ExtId {
        self.counter
    }
    pub(crate) fn set_id_counter(&mut self, counter: ExtId) {
        self.counter = counter;
    }
}
impl<T, ExtId, IntId, Err> Clone for UEntityContainer<T, ExtId, IntId, Err>
where
    T: Clone,
    ExtId: Copy,
    IntId: Copy,
{
    fn clone(&self) -> Self {
        Self {
            counter: self.counter,
            data: self.data.clone(),
            ext_id_to_int_id: self.ext_id_to_int_id.clone(),
            detached: self.detached.clone(),
            phantom: std::marker::PhantomData,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, util::RSet};

    impl<T, ExtId, IntId, Err> UEntityContainer<T, ExtId, IntId, Err>
    where
        IntId: Hash + DenseId,
        ExtId: Eq + Hash,
    {
        #[inline(always)]
        pub(crate) fn try_get(&self, int_id: IntId) -> Option<&T> {
            self.data.get(int_id)
        }
        #[inline(always)]
        pub(crate) fn values(&self) -> impl ExactSizeIterator<Item = &T> {
            self.ext_id_to_int_id
                .values()
                .map(|&int_id| self.data.get(int_id).unwrap())
        }
        pub(in crate::ud) fn consistency_check(&self) -> DebugResult {
            let Self {
                data,
                ext_id_to_int_id,
                detached,
                // Not checked
                counter: _,
                phantom: _,
            } = self;
            // Checked only outside of transactions, where nothing is detached
            if !detached.is_empty() {
                return Err(Default::default());
            }
            let seen_data: RSet<_> = data.iter().map(|(int_id, _)| int_id).collect();
            let seen_map: RSet<_> = ext_id_to_int_id.values().copied().collect();
            if seen_data.difference(&seen_map).next().is_some() || seen_map.difference(&seen_data).next().is_some() {
                return Err(Default::default());
            }
            Ok(())
        }
    }
}
