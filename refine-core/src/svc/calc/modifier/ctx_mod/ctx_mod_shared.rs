use crate::{
    svc::calc::ModContext,
    ud::{UFitId, UItemId},
};

#[derive(Copy, Clone)]
pub(in crate::svc::calc) struct CtxModifierGen<R> {
    pub(in crate::svc::calc) rmod: R,
    pub(in crate::svc::calc) ctx: ModContext,
}
impl<R> CtxModifierGen<R> {
    pub(in crate::svc::calc) fn new(rmod: R) -> Self {
        Self {
            rmod,
            ctx: ModContext::new(),
        }
    }
    pub(in crate::svc::calc) fn with_item(rmod: R, item_uid: UItemId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_item(item_uid),
        }
    }
    pub(in crate::svc::calc) fn with_fit(rmod: R, fit_uid: UFitId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_fit(fit_uid),
        }
    }
    pub(in crate::svc::calc) fn with_fit_item(rmod: R, fit_uid: UFitId, item_uid: UItemId) -> Self {
        Self {
            rmod,
            ctx: ModContext::with_fit_item(fit_uid, item_uid),
        }
    }
}
