use crate::{
    rd::REffectId,
    svc::{
        SvcCtx,
        calc::{Calc, CalcTwinsId},
    },
    ud::{UFitId, UItem, UItemId},
    util::RMap,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Entry & its key
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc::vast) struct MergedItem {
    pub(in crate::svc::vast) item_uid: UItemId,
    /// Items the entry stands for, including the one it holds.
    pub(in crate::svc::vast) item_count: usize,
    twins_key: Option<TwinsKey>,
}

/// The same for items which can be merged, unless their settings are different.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct TwinsKey {
    twins_id: CalcTwinsId,
    // Effect which holds an autocharge, and its fighter. The autocharge has cycles of that effect,
    // so both of them have to match
    holder: Option<(REffectId, CalcTwinsId)>,
}
impl TwinsKey {
    #[inline(always)]
    fn try_make(ctx: &SvcCtx, calc: &mut Calc, item_uid: UItemId, item: &UItem) -> Option<Self> {
        let twins_id = calc.get_item_twins_id(ctx, item_uid)?;
        // Twins of charges and modules already take each other into account
        let holder = match item {
            UItem::Autocharge(autocharge) => {
                let fighter_twins_id = calc.get_item_twins_id(ctx, autocharge.get_cont_item_uid())?;
                Some((autocharge.get_cont_effect_rid(), fighter_twins_id))
            }
            _ => None,
        };
        Some(Self { twins_id, holder })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Container
////////////////////////////////////////////////////////////////////////////////////////////////////
/// What items are listed for. Another list is needed if any of it is different.
#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::vast) struct MergedItemsKey {
    pub(in crate::svc::vast) fit_uid: UFitId,
    /// Whether something is applied to another item, which makes more item settings matter.
    pub(in crate::svc::vast) is_applied: bool,
}

/// Items to process, where twins are merged into one entry.
pub(in crate::svc::vast) struct MergedItems {
    // Not there if entries are outdated
    key: Option<MergedItemsKey>,
    entries: Vec<MergedItem>,
    entries_mapped: RMap<TwinsKey, usize>,
    entries_mapped_count: usize,
}
impl MergedItems {
    pub(super) fn new() -> Self {
        Self {
            key: None,
            entries: Vec::new(),
            entries_mapped: RMap::new(),
            entries_mapped_count: 0,
        }
    }
    pub(super) fn clear(&mut self) {
        // Containers are cleared when they are filled
        self.key = None;
    }
    /// Get merged items, listing them if there is no list for the key yet.
    ///
    /// Passed function tells if an item can be merged with its twins, i.e. if something besides
    /// attribute values can make its result different.
    pub(in crate::svc::vast) fn get_or_fill<I, F>(
        &mut self,
        key: MergedItemsKey,
        ctx: &SvcCtx,
        calc: &mut Calc,
        item_uids: I,
        can_merge: F,
    ) -> &[MergedItem]
    where
        I: Iterator<Item = UItemId>,
        F: Fn(&UItem) -> bool,
    {
        if self.key != Some(key) {
            self.fill(ctx, calc, item_uids, can_merge);
            self.key = Some(key);
        }
        &self.entries
    }
    // Private methods
    fn fill<I, F>(&mut self, ctx: &SvcCtx, calc: &mut Calc, item_uids: I, can_merge: F)
    where
        I: Iterator<Item = UItemId>,
        F: Fn(&UItem) -> bool,
    {
        self.entries.clear();
        if self.entries_mapped_count > 0 {
            self.entries_mapped.clear();
            self.entries_mapped_count = 0;
        }
        for item_uid in item_uids {
            let item = ctx.u_data.items.get(item_uid);
            let twins_key = TwinsKey::try_make(ctx, calc, item_uid, item).filter(|_| can_merge(item));
            if let Some(twins_key) = twins_key
                && let Some(position) = self.find_position(twins_key)
            {
                self.entries[position].item_count += 1;
                continue;
            }
            self.entries.push(MergedItem {
                item_uid,
                item_count: 1,
                twins_key,
            });
        }
    }
    #[inline(always)]
    fn find_position(&mut self, twins_key: TwinsKey) -> Option<usize> {
        // Linear vs map search
        match self.entries.len() <= 16 {
            true => self.entries.iter().position(|entry| entry.twins_key == Some(twins_key)),
            false => self.find_mapped_position(twins_key),
        }
    }
    #[inline(never)]
    fn find_mapped_position(&mut self, twins_key: TwinsKey) -> Option<usize> {
        // Entries added since the last search, all of them on the first one
        for (position, entry) in self.entries.iter().enumerate().skip(self.entries_mapped_count) {
            if let Some(entry_key) = entry.twins_key {
                self.entries_mapped.insert(entry_key, position);
            }
        }
        self.entries_mapped_count = self.entries.len();
        self.entries_mapped.get(&twins_key).copied()
    }
}
