use crate::{
    OptionalReload, PValue, UnitInterval, Value,
    stats::{StatCapSim, StatTimeOptions},
    svc::{
        Svc, SvcCtx,
        cycle::CseqCache,
        err::IntStatItemError,
        vast::{StatCapDeltaSrcKindsInt, StatCapSimStaggerInt, Vast},
    },
    ud::{UData, UItemId, USkillKey},
    util::RSet,
};

impl Svc {
    pub(crate) fn get_stat_item_cap_amount(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        Vast::get_stat_item_cap_amount(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_cap_delta(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        src_kinds: StatCapDeltaSrcKindsInt,
        time_options: StatTimeOptions,
        excluded_item_uids: &RSet<UItemId>,
        excluded_skill_keys: &RSet<USkillKey>,
    ) -> Result<Value, IntStatItemError<!>> {
        self.vast.get_stat_item_cap_delta(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            src_kinds,
            time_options,
            excluded_item_uids,
            excluded_skill_keys,
        )
    }
    pub(crate) fn get_stat_item_cap_sim(
        &mut self,
        cseq_cache: &mut CseqCache,
        u_data: &UData,
        item_uid: UItemId,
        cap_perc: UnitInterval,
        optional_reloads: Option<OptionalReload>,
        stagger: &StatCapSimStaggerInt,
        nosf_projectee_item_uid: Option<UItemId>,
    ) -> Result<StatCapSim, IntStatItemError<!>> {
        self.vast.get_stat_item_cap_sim(
            cseq_cache,
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            cap_perc,
            optional_reloads,
            stagger,
            nosf_projectee_item_uid,
        )
    }
    pub(crate) fn get_stat_item_neut_resist(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<UnitInterval, IntStatItemError<!>> {
        Vast::get_stat_item_neut_resist(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
}
