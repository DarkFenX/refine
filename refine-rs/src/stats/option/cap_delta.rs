use crate::{
    CmdResps, ItemId, ItemIdBr,
    err::BrResolveError,
    misc::BrResolveFallible,
    stats::{StatCapDeltaSrcKinds, StatTimeOptions, StatTimeOptionsSim},
};

pub type StatOptionCapDelta = StatOptionCapDeltaGen<ItemId>;
pub type StatOptionCapDeltaBr = StatOptionCapDeltaGen<ItemIdBr>;

#[doc(hidden)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(bound(deserialize = "I: serde::Deserialize<'de>"))
)]
#[derive(Clone)]
pub struct StatOptionCapDeltaGen<I> {
    #[cfg_attr(feature = "serde", serde(default))]
    pub(in crate::stats) src_kinds: StatCapDeltaSrcKinds<I> = StatCapDeltaSrcKinds::default(),
    /// Unlike other stats, default is sim mode over burst mode
    #[cfg_attr(feature = "serde", serde(default = "time_default"))]
    pub(in crate::stats) time: StatTimeOptions = StatTimeOptions::Sim(StatTimeOptionsSim { .. }),
    #[cfg_attr(feature = "serde", serde(default))]
    pub(in crate::stats) excluded_item_ids: Vec<I> = Vec::new(),
}
const impl<I> Default for StatOptionCapDeltaGen<I> {
    fn default() -> Self {
        Self { .. }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> StatOptionCapDeltaGen<I> {
    pub const fn new() -> Self {
        Self::default()
    }
    pub const fn with_src_kinds(mut self, src_kinds: StatCapDeltaSrcKinds<I>) -> Self
    where
        I: [const] std::marker::Destruct,
    {
        self.src_kinds = src_kinds;
        self
    }
    pub const fn with_time(mut self, time: StatTimeOptions) -> Self {
        self.time = time;
        self
    }
    /// Excluded items do not contribute to the delta directly. Indirect contributions are not
    /// covered by this.
    ///
    /// For example:
    /// - a laser draining ship cap on every cycle is a direct contribution;
    /// - a heat sink which increases rate of cap drain by lasers, is indirect;
    /// - a cap battery is a direct contribution;
    /// - some theoretical skill which increases cap provided by a cap battery is indirect.
    pub fn with_excluded_item_ids(mut self, excluded_item_ids: impl IntoIterator<Item = I>) -> Self {
        self.excluded_item_ids.extend(excluded_item_ids);
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Backref resolution
////////////////////////////////////////////////////////////////////////////////////////////////////
impl BrResolveFallible for StatOptionCapDeltaBr {
    type Target = StatOptionCapDelta;
    fn br_resolve_fallible(self, resps: &CmdResps) -> Result<Self::Target, BrResolveError> {
        Ok(Self::Target {
            src_kinds: self.src_kinds.try_map_ids(|item_id| resps.resolve_item_id(item_id))?,
            time: self.time,
            excluded_item_ids: resps.resolve_item_ids_lossy(self.excluded_item_ids),
        })
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
fn time_default() -> StatTimeOptions {
    StatTimeOptions::Sim(StatTimeOptionsSim { .. })
}
