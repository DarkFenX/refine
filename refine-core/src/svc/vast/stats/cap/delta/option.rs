use crate::{
    ItemId, OptionExt, UnitInterval,
    svc::vast::shared::{DefOption, DefOptionExt},
    ud::{ProjecteeUidError, UData, UItemId},
};

/// Capacitor change sources which will be considered for cap delta stats.
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Copy, Clone)]
pub struct StatCapDeltaSrcKinds<I = ItemId> {
    #[cfg_attr(feature = "serde", serde(default = "custom_serde::src_default"))]
    default: bool = true,
    #[cfg_attr(feature = "serde", serde(default))]
    regen: DefOptionExt<StatCapDeltaRegen> = DefOptionExt::Default,
    #[cfg_attr(feature = "serde", serde(default))]
    cap_injectors: DefOption = DefOption::Default,
    #[cfg_attr(feature = "serde", serde(default))]
    nosfs: DefOptionExt<StatCapDeltaNosfs<I>> = DefOptionExt::Default,
    #[cfg_attr(feature = "serde", serde(default))]
    consumers: DefOption = DefOption::Default,
    #[cfg_attr(feature = "serde", serde(default))]
    incoming_transfers: DefOption = DefOption::Default,
    #[cfg_attr(feature = "serde", serde(default))]
    incoming_neuts: DefOption = DefOption::Default,
}
const impl<I> Default for StatCapDeltaSrcKinds<I> {
    fn default() -> Self {
        Self { .. }
    }
}
impl<I> StatCapDeltaSrcKinds<I> {
    /// True to have all supported sources enabled by default, false to have them disabled.
    pub const fn new(default: bool) -> Self {
        Self { default, .. }
    }
    pub const fn with_regen(mut self, option: OptionExt<StatCapDeltaRegen>) -> Self {
        self.regen = option.into();
        self
    }
    pub const fn with_cap_injectors(mut self, enabled: bool) -> Self {
        self.cap_injectors = enabled.into();
        self
    }
    pub const fn with_nosfs(mut self, option: OptionExt<StatCapDeltaNosfs<I>>) -> Self
    where
        I: [const] std::marker::Destruct,
    {
        self.nosfs = option.into();
        self
    }
    pub const fn with_consumers(mut self, enabled: bool) -> Self {
        self.consumers = enabled.into();
        self
    }
    pub const fn with_incoming_transfers(mut self, enabled: bool) -> Self {
        self.incoming_transfers = enabled.into();
        self
    }
    pub const fn with_incoming_neuts(mut self, enabled: bool) -> Self {
        self.incoming_neuts = enabled.into();
        self
    }
}

#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Copy, Clone, Default)]
pub struct StatCapDeltaRegen {
    #[cfg_attr(feature = "serde", serde(default = "custom_serde::cap_perc_default"))]
    pub cap_perc: UnitInterval = UnitInterval::from_f64_clamped(0.25),
}

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Copy, Clone)]
pub struct StatCapDeltaNosfs<I = ItemId> {
    pub projectee_item_id: Option<I> = None,
}
const impl<I> Default for StatCapDeltaNosfs<I> {
    fn default() -> Self {
        Self { .. }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I1> StatCapDeltaSrcKinds<I1> {
    pub fn try_map_ids<I2, E, M>(self, mut item_mapper: M) -> Result<StatCapDeltaSrcKinds<I2>, E>
    where
        M: FnMut(I1) -> Result<I2, E>,
    {
        Ok(StatCapDeltaSrcKinds {
            default: self.default,
            regen: self.regen,
            cap_injectors: self.cap_injectors,
            nosfs: match self.nosfs {
                DefOptionExt::Default => DefOptionExt::Default,
                DefOptionExt::Disabled => DefOptionExt::Disabled,
                DefOptionExt::Enabled => DefOptionExt::Enabled,
                DefOptionExt::EnabledExtended(nosfs) => DefOptionExt::EnabledExtended(StatCapDeltaNosfs {
                    projectee_item_id: match nosfs.projectee_item_id {
                        Some(projectee_item_id) => Some(item_mapper(projectee_item_id)?),
                        None => None,
                    },
                }),
            },
            consumers: self.consumers,
            incoming_transfers: self.incoming_transfers,
            incoming_neuts: self.incoming_neuts,
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Internal-only
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone)]
pub(crate) struct StatCapDeltaSrcKindsInt {
    pub(crate) regen: Option<StatCapDeltaRegen>,
    pub(crate) cap_injectors: bool,
    pub(crate) nosfs: Option<StatCapDeltaNosfsOptionsInt>,
    pub(crate) consumers: bool,
    pub(crate) incoming_transfers: bool,
    pub(crate) incoming_neuts: bool,
}
impl StatCapDeltaSrcKindsInt {
    pub(crate) fn from_pub(pub_opts: &StatCapDeltaSrcKinds, u_data: &UData) -> Result<Self, ProjecteeUidError> {
        let StatCapDeltaSrcKinds {
            default,
            regen,
            cap_injectors,
            nosfs,
            consumers,
            incoming_transfers,
            incoming_neuts,
        } = pub_opts;
        Ok(Self {
            regen: regen.is_enabled(*default),
            cap_injectors: cap_injectors.is_enabled(*default),
            nosfs: match nosfs.is_enabled(*default) {
                Some(pub_opt) => Some(StatCapDeltaNosfsOptionsInt::from_pub(pub_opt, u_data)?),
                None => None,
            },
            consumers: consumers.is_enabled(*default),
            incoming_transfers: incoming_transfers.is_enabled(*default),
            incoming_neuts: incoming_neuts.is_enabled(*default),
        })
    }
}

#[derive(Copy, Clone, Default)]
pub(crate) struct StatCapDeltaNosfsOptionsInt {
    pub(super) projectee_item_uid: Option<UItemId> = None,
}
impl StatCapDeltaNosfsOptionsInt {
    fn from_pub(pub_opt: StatCapDeltaNosfs, u_data: &UData) -> Result<Self, ProjecteeUidError> {
        Ok(Self {
            projectee_item_uid: match pub_opt.projectee_item_id {
                Some(projectee_item_id) => Some(u_data.get_projectee_uid(projectee_item_id)?),
                None => None,
            },
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
mod custom_serde {
    use super::*;

    pub(super) fn src_default() -> bool {
        true
    }

    pub(super) fn cap_perc_default() -> UnitInterval {
        UnitInterval::from_f64_clamped(0.25)
    }
}
