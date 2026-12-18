use crate::ud::{UItemId, USkillKey};

/// Internal identity of a "unified" item (normal item or skill item).
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) enum UUnifiedItemKey {
    Item(UItemId),
    Skill(USkillKey),
}
