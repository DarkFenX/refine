use crate::{
    ItemId, OptionalReload, PValue, UnitInterval, Value,
    stats::{
        FitStats, StatCapDeltaSrcKinds, StatCapSim, StatCapSimStagger, StatTimeOptions,
        err::{StatFitShipAppliedError, StatFitShipError},
    },
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FitStats<'sol> {
    pub fn get_stat_cap_amount(&mut self) -> Result<PValue, StatFitShipError<!>> {
        Ok(self.get_ship_for_stats()?.get_stat_cap_amount()?)
    }
    /// Excluded items do not contribute to the delta directly. Indirect contributions are not
    /// covered by this.
    pub fn get_stat_cap_delta(
        &mut self,
        src_kinds: StatCapDeltaSrcKinds,
        time_options: StatTimeOptions,
        excluded_item_ids: &[ItemId],
    ) -> Result<Value, StatFitShipAppliedError<!>> {
        Ok(self
            .get_ship_for_stats()?
            .get_stat_cap_delta(src_kinds, time_options, excluded_item_ids)?)
    }
    pub fn get_stat_cap_sim(
        &mut self,
        cap_perc: UnitInterval,
        optional_reloads: Option<OptionalReload>,
        stagger: &StatCapSimStagger,
        nosf_projectee_item_id: Option<&ItemId>,
    ) -> Result<StatCapSim, StatFitShipAppliedError<!>> {
        Ok(self
            .get_ship_for_stats()?
            .get_stat_cap_sim(cap_perc, optional_reloads, stagger, nosf_projectee_item_id)?)
    }
    pub fn get_stat_neut_resist(&mut self) -> Result<UnitInterval, StatFitShipError<!>> {
        Ok(self.get_ship_for_stats()?.get_stat_neut_resist()?)
    }
}
