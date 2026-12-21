use itertools::Itertools;

use crate::{
    ItemId, ItemKind,
    err::basic::{ItemFoundError, ItemKindMatchError, ItemReceiveProjError},
    ud::{UItem, UItemId, UProjData, USkillKey, UUnifiedItemKey},
    util::{LibDefault, LibIncrement, PDenseRm, RMap},
};

/// Manages items & public item IDs, since those concepts do not entirely match.
///
/// Skills are not stored here, but their item IDs are.
#[derive(Clone)]
pub(crate) struct UItems {
    counter: ItemId,
    data: PDenseRm<UItemId, UItem>,
    ids: RMap<ItemId, UUnifiedItemKey>,
    // Items which are kept in storage while unmapped
    detached: Vec<UItemId>,
}
impl UItems {
    pub(in crate::ud) fn new(capacity: usize) -> Self {
        Self {
            counter: ItemId::lib_default(),
            data: PDenseRm::with_capacity(capacity),
            ids: RMap::with_capacity(capacity),
            detached: Vec::new(),
        }
    }
    pub(crate) fn alloc_id(&mut self) -> ItemId {
        let start = self.counter;
        while self.ids.contains_key(&self.counter) {
            self.counter.lib_increment();
            if start == self.counter {
                panic!("ran out of item ID space");
            }
        }
        let item_id = self.counter;
        self.counter.lib_increment();
        item_id
    }
    #[inline(always)]
    pub(crate) fn get_ukey_by_id(&self, item_id: &ItemId) -> Option<UUnifiedItemKey> {
        self.ids.get(item_id).copied()
    }
    #[inline(always)]
    pub(crate) fn get_ukey_by_id_err(&self, item_id: &ItemId) -> Result<UUnifiedItemKey, ItemFoundError> {
        match self.get_ukey_by_id(item_id) {
            Some(item_ukey) => Ok(item_ukey),
            None => Err(ItemFoundError { item_id: *item_id }),
        }
    }
    #[inline(always)]
    pub(crate) fn get_uid_by_id<E>(&self, item_id: &ItemId, expected_kind: ItemKind) -> Result<UItemId, E>
    where
        E: From<ItemFoundError> + From<ItemKindMatchError>,
    {
        match self.get_ukey_by_id_err(item_id)? {
            UUnifiedItemKey::Item(item_uid) => Ok(item_uid),
            UUnifiedItemKey::Skill(..) => Err(ItemKindMatchError {
                item_id: *item_id,
                expected_kind,
                actual_kind: ItemKind::Skill,
            }
            .into()),
        }
    }
    pub(crate) fn get_projectee_uid_by_id<E>(&self, item_id: &ItemId) -> Result<UItemId, E>
    where
        E: From<ItemFoundError> + From<ItemReceiveProjError>,
    {
        match self.get_ukey_by_id_err(item_id)? {
            UUnifiedItemKey::Item(item_uid) => Ok(item_uid),
            UUnifiedItemKey::Skill(..) => Err(ItemReceiveProjError {
                item_id: *item_id,
                item_kind: ItemKind::Skill,
            }
            .into()),
        }
    }
    #[inline(always)]
    pub(crate) fn get_id_by_uid(&self, item_uid: UItemId) -> ItemId {
        self.get(item_uid).get_item_id()
    }
    // Items
    pub(crate) fn add(&mut self, item: UItem) -> UItemId {
        let item_id = item.get_item_id();
        let has_projs = item.has_projs();
        let item_uid = self.data.insert(item);
        self.ids.insert(item_id, UUnifiedItemKey::Item(item_uid));
        if has_projs {
            self.projectee_reg(item_uid);
        }
        item_uid
    }
    #[inline(always)]
    pub(crate) fn get(&self, item_uid: UItemId) -> &UItem {
        // Internal IDs are supposed to be valid throughout whole lib, so just unwrap
        self.data.get(item_uid).unwrap()
    }
    pub(crate) fn get_mut(&mut self, item_uid: UItemId) -> &mut UItem {
        // Internal IDs are supposed to be valid throughout whole lib, so just unwrap
        self.data.get_mut(item_uid).unwrap()
    }
    pub(crate) fn remove(&mut self, item_uid: UItemId) -> UItem {
        if self.get(item_uid).has_projs() {
            self.projectee_unreg(item_uid);
        }
        let item = self.data.remove(item_uid);
        self.ids.remove(&item.get_item_id());
        item
    }
    /// Iterates over items, except for detached ones.
    #[inline(always)]
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (UItemId, &UItem)> {
        UItemsIter {
            inner: self.data.iter(),
            detached: &self.detached,
            remaining: self.data.len() - self.detached.len(),
        }
    }
    #[inline(always)]
    pub(crate) fn keys(&self) -> impl ExactSizeIterator<Item = UItemId> {
        self.iter().map(|(item_uid, _)| item_uid)
    }
    pub(crate) fn values_mut(&mut self) -> impl ExactSizeIterator<Item = &mut UItem> {
        self.data.iter_mut().map(|(_, item)| item)
    }
    // Projections
    /// Projector and projectee have to be of kinds which support it.
    pub(crate) fn add_proj(&mut self, projector_uid: UItemId, projectee_uid: UItemId, proj_data: Option<UProjData>) {
        let projs = self.get_mut(projector_uid).get_projs_mut().unwrap();
        projs.add(projectee_uid, proj_data);
        self.projector_reg(projector_uid, projectee_uid);
    }
    /// Projector and projectee have to be of kinds which support it.
    pub(crate) fn remove_proj(&mut self, projector_uid: UItemId, projectee_uid: UItemId) {
        let projs = self.get_mut(projector_uid).get_projs_mut().unwrap();
        projs.remove(projectee_uid);
        self.projector_unreg(projector_uid, projectee_uid);
    }
    // Skills
    pub(crate) fn add_skill(&mut self, item_id: ItemId, skill_key: USkillKey) {
        self.ids.insert(item_id, UUnifiedItemKey::Skill(skill_key));
    }
    pub(crate) fn remove_skill(&mut self, item_id: &ItemId) {
        self.ids.remove(item_id);
    }
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Undo support
    ////////////////////////////////////////////////////////////////////////////////////////////////
    pub(crate) fn detach(&mut self, item_uid: UItemId) {
        let item = self.get(item_uid);
        let item_id = item.get_item_id();
        if item.has_projs() {
            self.projectee_unreg(item_uid);
        }
        self.ids.remove(&item_id);
        self.detached.push(item_uid);
    }
    pub(crate) fn reattach(&mut self, item_uid: UItemId) {
        let item = self.get(item_uid);
        let item_id = item.get_item_id();
        if item.has_projs() {
            self.projectee_reg(item_uid);
        }
        self.ids.insert(item_id, UUnifiedItemKey::Item(item_uid));
        // Rollback reattaches in reverse order of detaching, so the item is normally the last
        // one; only sub-items of one parent can come in a different order
        let pos = self.detached.iter().rposition(|&v| v == item_uid).unwrap();
        self.detached.swap_remove(pos);
    }
    #[inline(always)]
    pub(crate) fn has_detached(&self) -> bool {
        !self.detached.is_empty()
    }
    pub(crate) fn evict_detached(&mut self) {
        while let Some(item_uid) = self.detached.pop() {
            self.data.remove(item_uid);
        }
    }
    #[inline(always)]
    pub(crate) fn get_id_counter(&self) -> ItemId {
        self.counter
    }
    pub(crate) fn set_id_counter(&mut self, counter: ItemId) {
        self.counter = counter;
    }
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Private methods
    ////////////////////////////////////////////////////////////////////////////////////////////////
    fn projector_reg(&mut self, projector_uid: UItemId, projectee_uid: UItemId) {
        let in_projs = self.get_mut(projectee_uid).get_in_projs_mut().unwrap();
        in_projs.insert(projector_uid);
    }
    fn projector_unreg(&mut self, projector_uid: UItemId, projectee_uid: UItemId) {
        let in_projs = self.get_mut(projectee_uid).get_in_projs_mut().unwrap();
        in_projs.remove(&projector_uid);
    }
    #[inline(never)]
    fn projectee_reg(&mut self, projector_uid: UItemId) {
        let Some(projs) = self.get(projector_uid).get_projs() else {
            return;
        };
        for projectee_uid in projs.iter_projectees().collect_vec() {
            self.projector_reg(projector_uid, projectee_uid);
        }
    }
    #[inline(never)]
    fn projectee_unreg(&mut self, projector_uid: UItemId) {
        let Some(projs) = self.get(projector_uid).get_projs() else {
            return;
        };
        for projectee_uid in projs.iter_projectees().collect_vec() {
            self.projector_unreg(projector_uid, projectee_uid);
        }
    }
}

struct UItemsIter<'a, I> {
    inner: I,
    detached: &'a [UItemId],
    remaining: usize,
}
impl<'a, I> Iterator for UItemsIter<'a, I>
where
    I: Iterator<Item = (UItemId, &'a UItem)>,
{
    type Item = (UItemId, &'a UItem);
    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (item_uid, item) = self.inner.next()?;
            if self.detached.is_empty() || !self.detached.contains(&item_uid) {
                self.remaining -= 1;
                return Some((item_uid, item));
            }
        }
    }
    #[inline(always)]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}
impl<'a, I> ExactSizeIterator for UItemsIter<'a, I> where I: Iterator<Item = (UItemId, &'a UItem)> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl UItems {
        #[inline(always)]
        pub(crate) fn try_get(&self, item_uid: UItemId) -> Option<&UItem> {
            self.data.get(item_uid)
        }
        pub(in crate::ud) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                data,
                ids,
                detached,
                // Not checked
                counter: _,
            } = self;
            // Checked only outside of transactions, where nothing is detached
            if !detached.is_empty() {
                return Err(Default::default());
            }
            // Every stored item is known by its ID, and every item ID leads to that item
            let mut item_id_count = 0;
            for (&item_id, &ukey) in ids.iter() {
                match ukey {
                    UUnifiedItemKey::Item(item_uid) => {
                        item_id_count += 1;
                        match data.get(item_uid) {
                            Some(item) if item.get_item_id() == item_id => (),
                            _ => return Err(Default::default()),
                        }
                    }
                    // Every skill ID has to lead to a skill which knows it
                    UUnifiedItemKey::Skill(skill_key) => {
                        let Some(fit) = u_data.fits.try_get(skill_key.fit_uid) else {
                            return Err(Default::default());
                        };
                        match fit.skills.get(&skill_key.type_aid) {
                            Some(fit_skill) if fit_skill.item_id == item_id => (),
                            _ => return Err(Default::default()),
                        }
                    }
                }
            }
            if item_id_count != data.len() {
                return Err(Default::default());
            }
            // The other direction: no skill without its ID being known here
            let skill_count: usize = u_data.fits.values().map(|fit| fit.skills.len()).sum();
            if skill_count != ids.len() - item_id_count {
                return Err(Default::default());
            }
            // Projections are tracked on both projectors and projectees
            for (item_uid, item) in data.iter() {
                if let Some(mut projectee_uids) = item.iter_projectees()
                    && !projectee_uids.all(|projectee_uid| {
                        data.get(projectee_uid)
                            .and_then(|projectee_item| projectee_item.iter_in_projs())
                            .is_some_and(|mut projector_uids| projector_uids.contains(&item_uid))
                    })
                {
                    return Err(Default::default());
                }
                if let Some(mut projector_uids) = item.iter_in_projs()
                    && !projector_uids.all(|projector_uid| {
                        data.get(projector_uid)
                            .and_then(|projector_item| projector_item.get_projs())
                            .is_some_and(|projs| projs.contains(item_uid))
                    })
                {
                    return Err(Default::default());
                }
            }
            Ok(())
        }
    }
}
