use crate::{ad::AItemId, ud::UFitId};

/// Identity of a skill.
///
/// Skills are not stored as items; a skill is known by data stored in this type.
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(crate) struct USkillKey {
    pub(crate) fit_uid: UFitId,
    pub(crate) type_aid: AItemId,
}
impl USkillKey {
    pub(crate) fn new(fit_uid: UFitId, type_aid: AItemId) -> Self {
        Self { fit_uid, type_aid }
    }
}
