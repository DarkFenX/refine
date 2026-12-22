use crate::{svc::Vast, ud::UFitId};

impl Vast {
    pub(in crate::svc) fn fit_added(&mut self, fit_uid: UFitId) {
        self.fit_datas.grow_to(fit_uid);
    }
    pub(in crate::svc) fn fit_removed(&mut self, fit_uid: UFitId) {
        self.fit_datas.take(fit_uid);
    }
}
