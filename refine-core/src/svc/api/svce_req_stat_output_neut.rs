use crate::{
    PValue,
    stats::{StatItemChargeOptions, StatNeutItemKinds, StatTimeOptions, err::StatCycleError},
    svc::{Svc, SvcCtx, Vast, cycle::CseqCache, err::IntStatItemError},
    ud::{UData, UFitId, UItemId},
};

impl Svc {
    pub(crate) fn get_stat_fits_outgoing_nps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatNeutItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        self.vast.get_stat_fits_outgoing_nps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uids,
            item_kinds,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_fit_outgoing_nps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uid: UFitId,
        item_kinds: StatNeutItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        self.vast.get_stat_fit_outgoing_nps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uid,
            item_kinds,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_item_outgoing_nps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        charge_options: StatItemChargeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<PValue, IntStatItemError<StatCycleError>> {
        Vast::get_stat_item_outgoing_nps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            time_options,
            charge_options,
            projectee_uid,
        )
    }
}
