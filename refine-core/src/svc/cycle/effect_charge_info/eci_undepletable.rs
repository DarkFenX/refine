use crate::{InfCount, svc::cycle::effect_charge_info::shared::EffectChargeInfo};

pub(super) fn get_eci_undepletable() -> EffectChargeInfo {
    EffectChargeInfo {
        fully_charged: InfCount::Infinite,
        part_charged: None,
        can_run_uncharged: false,
    }
}
