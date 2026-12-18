use crate::{rd::RAttrId, ud::UUnifiedItemKey};

#[derive(Copy, Clone)]
pub(crate) struct CalcModInfoAffector {
    pub(crate) item_ukey: UUnifiedItemKey,
    pub(crate) attr_rid: Option<RAttrId>,
}
