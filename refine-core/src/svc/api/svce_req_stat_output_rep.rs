use crate::{
    PValue,
    stats::{StatOutRepItemKinds, StatOutReps, StatTimeOptions, err::StatCycleError},
    svc::{Svc, SvcCtx, cycle::CseqCache, err::IntStatItemError, vast::Vast},
    ud::{UData, UFitId, UItemId},
};

impl Svc {
    pub(crate) fn get_stat_fits_outgoing_rps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uids: impl Iterator<Item = UFitId>,
        item_kinds: StatOutRepItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> StatOutReps {
        self.vast.get_stat_fits_outgoing_rps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uids,
            item_kinds,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_fit_outgoing_rps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uid: UFitId,
        item_kinds: StatOutRepItemKinds,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> StatOutReps {
        self.vast.get_stat_fit_outgoing_rps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uid,
            item_kinds,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_item_outgoing_rps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<StatOutReps, IntStatItemError<StatCycleError>> {
        Vast::get_stat_item_outgoing_rps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_fits_outgoing_cps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uids: impl Iterator<Item = UFitId>,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        self.vast.get_stat_fits_outgoing_cps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uids,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_fit_outgoing_cps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        fit_uid: UFitId,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> PValue {
        self.vast.get_stat_fit_outgoing_cps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            fit_uid,
            time_options,
            projectee_uid,
        )
    }
    pub(crate) fn get_stat_item_outgoing_cps(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        time_options: StatTimeOptions,
        projectee_uid: Option<UItemId>,
    ) -> Result<PValue, IntStatItemError<StatCycleError>> {
        Vast::get_stat_item_outgoing_cps(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            time_options,
            projectee_uid,
        )
    }
}
