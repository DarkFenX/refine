use crate::{
    ItemId, ItemKind,
    err::basic::{ItemFoundError, ItemKindMatchError, ItemReceiveProjError},
    ud::{UItem, UItemId, USkillKey, UUnifiedItemKey, container::UEntityContainer},
    util::RMap,
};

/// Manages items & public item IDs, since those concepts do not entirely match
#[derive(Clone)]
pub(crate) struct UItems {
    normal_items: UEntityContainer<UItem, ItemId, UItemId, ItemFoundError>,
    skills: RMap<ItemId, USkillKey>,
}
impl UItems {
    pub(in crate::ud) fn new(capacity: usize) -> Self {
        Self {
            normal_items: UEntityContainer::new(capacity),
            skills: RMap::new(),
        }
    }
    pub(crate) fn alloc_id(&mut self) -> ItemId {
        self.normal_items
            .alloc_id_excluding(|item_id| self.skills.contains_key(item_id))
    }
    #[inline(always)]
    pub(crate) fn get_ukey_by_id(&self, item_id: &ItemId) -> Option<UUnifiedItemKey> {
        match self.normal_items.get_int_id_by_ext_id(item_id) {
            Some(item_uid) => Some(UUnifiedItemKey::Item(item_uid)),
            None => self
                .skills
                .get(item_id)
                .map(|&skill_key| UUnifiedItemKey::Skill(skill_key)),
        }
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
        self.normal_items.get_ext_id_by_int_id(item_uid)
    }
    // Items
    pub(crate) fn add(&mut self, item: UItem) -> UItemId {
        self.normal_items.add(item)
    }
    #[inline(always)]
    pub(crate) fn get(&self, item_uid: UItemId) -> &UItem {
        self.normal_items.get(item_uid)
    }
    pub(crate) fn get_mut(&mut self, item_uid: UItemId) -> &mut UItem {
        self.normal_items.get_mut(item_uid)
    }
    pub(crate) fn remove(&mut self, item_uid: UItemId) -> UItem {
        self.normal_items.remove(item_uid)
    }
    #[inline(always)]
    pub(crate) fn iter(&self) -> impl ExactSizeIterator<Item = (UItemId, &UItem)> {
        self.normal_items.iter()
    }
    #[inline(always)]
    pub(crate) fn keys(&self) -> impl ExactSizeIterator<Item = UItemId> {
        self.normal_items.keys()
    }
    pub(crate) fn values_mut(&mut self) -> impl ExactSizeIterator<Item = &mut UItem> {
        self.normal_items.values_mut()
    }
    // Skills
    pub(crate) fn add_skill(&mut self, item_id: ItemId, skill_key: USkillKey) {
        self.skills.insert(item_id, skill_key);
    }
    pub(crate) fn remove_skill(&mut self, item_id: &ItemId) {
        self.skills.remove(item_id);
    }
    ////////////////////////////////////////////////////////////////////////////////////////////////
    // Undo support
    ////////////////////////////////////////////////////////////////////////////////////////////////
    pub(crate) fn detach(&mut self, item_uid: UItemId) {
        self.normal_items.detach(item_uid);
    }
    pub(crate) fn reattach(&mut self, item_uid: UItemId) {
        self.normal_items.reattach(item_uid);
    }
    #[inline(always)]
    pub(crate) fn has_detached(&self) -> bool {
        self.normal_items.has_detached()
    }
    pub(crate) fn evict_detached(&mut self) {
        self.normal_items.evict_detached();
    }
    #[inline(always)]
    pub(crate) fn get_id_counter(&self) -> ItemId {
        self.normal_items.get_id_counter()
    }
    pub(crate) fn set_id_counter(&mut self, counter: ItemId) {
        self.normal_items.set_id_counter(counter);
    }
}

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
            self.normal_items.try_get(item_uid)
        }
        pub(in crate::ud) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { normal_items, skills } = self;
            normal_items.consistency_check()?;
            // Every skill ID has to lead to a skill which knows it, and cannot be an item ID
            for (item_id, skill_key) in skills.iter() {
                if normal_items.get_int_id_by_ext_id(item_id).is_some() {
                    return Err(Default::default());
                }
                let Some(fit) = u_data.fits.try_get(skill_key.fit_uid) else {
                    return Err(Default::default());
                };
                match fit.skills.get(&skill_key.type_aid) {
                    Some(fit_skill) if fit_skill.item_id == *item_id => (),
                    _ => return Err(Default::default()),
                }
            }
            // The other direction: no skill without its ID being known here
            let skill_count: usize = u_data.fits.values().map(|fit| fit.skills.len()).sum();
            if skill_count != skills.len() {
                return Err(Default::default());
            }
            Ok(())
        }
    }
}
