use crate::ad::AState;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum RState {
    Ghost,
    Disabled,
    Offline,
    Online,
    Active,
    Overload,
}
impl RState {
    const ALL: [Self; std::mem::variant_count::<Self>()] = [
        Self::Ghost,
        Self::Disabled,
        Self::Offline,
        Self::Online,
        Self::Active,
        Self::Overload,
    ];
    pub(crate) const COUNT: usize = Self::ALL.len();
    pub(crate) fn above_up_to(low: Self, high: Self) -> &'static [Self] {
        &Self::ALL[low as usize + 1..=high as usize]
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl RState {
    pub(in crate::rd::data) fn from_a_state(a_state: AState) -> Self {
        match a_state {
            AState::Disabled => Self::Disabled,
            AState::Offline => Self::Offline,
            AState::Online => Self::Online,
            AState::Active => Self::Active,
            AState::Overload => Self::Overload,
        }
    }
}
