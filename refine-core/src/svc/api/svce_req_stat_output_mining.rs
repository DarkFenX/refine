use crate::{
    stats::{StatMining, StatMiningItemKinds, StatMiningResourceKind, StatTimeOptions, err::StatCycleError},
    svc::{Svc, SvcCtx, Vast, cycle::CseqCache, err::IntStatItemError},
    ud::{UData, UFitId, UItemId},
};

impl Svc {
    pub(crate) fn get_stat_fits_mps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatMiningItemKinds,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> StatMining {
        self.vast.get_stat_fits_mps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uids,
            item_kinds,
            time_options,
            resource_kind,
        )
    }
    pub(crate) fn get_stat_fit_mps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uid: UFitId,
        item_kinds: StatMiningItemKinds,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> StatMining {
        self.vast.get_stat_fit_mps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uid,
            item_kinds,
            time_options,
            resource_kind,
        )
    }
    pub(crate) fn get_stat_item_mps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        resource_kind: StatMiningResourceKind,
    ) -> Result<StatMining, IntStatItemError<StatCycleError>> {
        Vast::get_stat_item_mps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            time_options,
            resource_kind,
        )
    }
}
