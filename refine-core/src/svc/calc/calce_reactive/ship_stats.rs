use crate::{PValue, util::DmgKinds};

pub(super) struct ReactiveShipStats {
    pub(super) resos: DmgKinds<PValue>,
    pub(super) breacher_reso: PValue,
    pub(super) total_hp: PValue,
}
