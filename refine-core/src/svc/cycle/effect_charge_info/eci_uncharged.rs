use crate::{Count, InfCount, svc::cycle::effect_charge_info::shared::EffectChargeInfo};

pub(super) fn get_eci_uncharged() -> EffectChargeInfo {
    EffectChargeInfo {
        fully_charged: InfCount::Count(Count::ZERO),
        part_charged: None,
        can_run_uncharged: true,
    }
}
