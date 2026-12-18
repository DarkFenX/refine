use crate::{rd::REffectId, svc::cycle::CycleFailureReason, ud::UItemId};

#[derive(Copy, Clone)]
pub(in crate::svc) struct CycleFailure {
    pub(in crate::svc) item_uid: UItemId,
    pub(in crate::svc) effect_rid: REffectId,
    pub(in crate::svc) reason: CycleFailureReason,
}
