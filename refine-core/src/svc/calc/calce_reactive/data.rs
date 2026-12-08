use super::kind::ReactiveKind;
use crate::{
    svc::calc::CalcAttrVals,
    ud::{UFitId, UItemId},
    util::{DmgKinds, RMap, SDenseRSet},
};

#[derive(Clone)]
pub(in crate::svc::calc) struct ReactiveSim {
    shield: ReactiveKindData,
    armor: ReactiveKindData,
}
impl ReactiveSim {
    pub(in crate::svc::calc) fn new() -> Self {
        Self {
            shield: ReactiveKindData::new(),
            armor: ReactiveKindData::new(),
        }
    }
    pub(super) fn get_kind_data(&self, kind: ReactiveKind) -> &ReactiveKindData {
        match kind {
            ReactiveKind::Shield => &self.shield,
            ReactiveKind::Armor => &self.armor,
        }
    }
    pub(super) fn get_kind_data_mut(&mut self, kind: ReactiveKind) -> &mut ReactiveKindData {
        match kind {
            ReactiveKind::Shield => &mut self.shield,
            ReactiveKind::Armor => &mut self.armor,
        }
    }
    pub(super) fn has_clearable_results(&self) -> bool {
        self.shield.has_clearable_results() || self.armor.has_clearable_results()
    }
}

// One item can have effects of both kinds, so each kind tracks its items and results on its own
#[derive(Clone)]
pub(super) struct ReactiveKindData {
    pub(super) resonances: RMap<UItemId, Option<DmgKinds<CalcAttrVals>>>,
    pub(super) by_fit: SDenseRSet<UFitId, UItemId>,
    pub(super) sim_running: bool,
}
impl ReactiveKindData {
    fn new() -> Self {
        Self {
            resonances: RMap::new(),
            by_fit: SDenseRSet::new(),
            sim_running: false,
        }
    }
    // While simulation is running, it is the one which manages results
    pub(super) fn has_clearable_results(&self) -> bool {
        !self.sim_running && !self.resonances.is_empty()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Debugging
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "dev")]
mod debug {
    use super::*;
    use crate::{dbg::DebugResult, ud::UData};

    impl ReactiveSim {
        pub(in crate::svc) fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self { shield, armor } = self;
            shield.consistency_check(u_data)?;
            armor.consistency_check(u_data)?;
            Ok(())
        }
    }

    impl ReactiveKindData {
        fn consistency_check(&self, u_data: &UData) -> DebugResult {
            let Self {
                resonances,
                by_fit,
                sim_running,
            } = self;
            for item_uid in resonances.keys() {
                item_uid.consistency_check(u_data, true)?;
                // Reactive hardener sim should never be running during debug requests
                if *sim_running {
                    return Err(Default::default());
                }
            }
            for (fit_uid, item_uids) in by_fit.iter() {
                fit_uid.consistency_check(u_data)?;
                for item_uid in item_uids {
                    item_uid.consistency_check(u_data, true)?;
                }
            }
            Ok(())
        }
    }
}
