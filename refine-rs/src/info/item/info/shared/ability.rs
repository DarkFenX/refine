use crate::{Count, EffectId};

#[cfg_attr(feature = "serde", derive(serde_tuple::Serialize_tuple))]
#[derive(Copy, Clone)]
pub struct AbilityInfo {
    pub effect_id: EffectId,
    pub state: bool,
    pub charge_count: Option<Count>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl AbilityInfo {
    pub(in crate::info::item) fn from_core(core_ability: rc::Ability) -> Self {
        Self {
            effect_id: core_ability.get_effect_id(),
            state: core_ability.get_state(),
            charge_count: core_ability.get_charge_count(),
        }
    }
}
