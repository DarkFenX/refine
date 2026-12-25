use super::shared::SIG_ROUND_DIGITS;
use crate::{PValue, Value, svc::calc::CalcAttrVals, ud::UItemId, util::DmgKinds};

#[derive(Eq, PartialEq, Hash)]
pub(super) struct ItemHistoryEntry {
    pub(super) item_uid: UItemId,
    pub(super) resonances: DmgKinds<Value>,
    pub(super) cycle_time_rounded: PValue,
}
impl ItemHistoryEntry {
    pub(super) fn new(
        item_uid: UItemId,
        cycle_time: PValue,
        resonances: &DmgKinds<CalcAttrVals>,
        round_resos: bool,
    ) -> Self {
        let resonances = match round_resos {
            true => DmgKinds {
                em: resonances.em.modified_l1.sig_rounded(SIG_ROUND_DIGITS),
                thermal: resonances.thermal.modified_l1.sig_rounded(SIG_ROUND_DIGITS),
                kinetic: resonances.kinetic.modified_l1.sig_rounded(SIG_ROUND_DIGITS),
                explosive: resonances.explosive.modified_l1.sig_rounded(SIG_ROUND_DIGITS),
            },
            false => DmgKinds {
                em: resonances.em.modified_l1,
                thermal: resonances.thermal.modified_l1,
                kinetic: resonances.kinetic.modified_l1,
                explosive: resonances.explosive.modified_l1,
            },
        };
        Self {
            item_uid,
            resonances,
            cycle_time_rounded: cycle_time.sig_rounded(SIG_ROUND_DIGITS),
        }
    }
}
