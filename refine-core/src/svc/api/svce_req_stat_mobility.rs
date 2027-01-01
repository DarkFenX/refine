use crate::{
    PValue,
    stats::{
        StatAlignTime, StatJump, StatJumpRange,
        err::{StatAlignTimeError, StatJumpError, StatMaxWarpRangeError, StatWarpSpeedError},
    },
    svc::{Svc, SvcCtx, Vast, err::IntStatItemError},
    ud::{UData, UFitId, UItemId},
};

impl Svc {
    pub(crate) fn get_stat_item_speed(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        Vast::get_stat_item_speed(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_align_time(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<StatAlignTime, IntStatItemError<StatAlignTimeError>> {
        Vast::get_stat_item_align_time(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_sig_radius(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        Vast::get_stat_item_sig_radius(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_mass(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<!>> {
        Vast::get_stat_item_mass(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_warp_speed(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<StatWarpSpeedError>> {
        Vast::get_stat_item_warp_speed(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_max_warp_range(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
    ) -> Result<PValue, IntStatItemError<StatMaxWarpRangeError>> {
        Vast::get_stat_item_max_warp_range(&SvcCtx::new(u_data, &self.eff_projs), &mut self.calc, item_uid)
    }
    pub(crate) fn get_stat_item_jump(
        &mut self,
        u_data: &UData,
        item_uid: UItemId,
        range: StatJumpRange,
        passenger_fit_uids: &[UFitId],
    ) -> Result<StatJump, IntStatItemError<StatJumpError>> {
        self.vast.get_stat_item_jump(
            &SvcCtx::new(u_data, &self.eff_projs),
            &mut self.calc,
            item_uid,
            range,
            passenger_fit_uids,
        )
    }
}
