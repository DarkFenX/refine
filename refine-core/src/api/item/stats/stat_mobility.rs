use itertools::Itertools;

use crate::{
    FitId, PValue,
    api::AffectionDir,
    stats::{
        ItemStats, StatAlignTime, StatCtlAffectors, StatJump, StatJumpRange,
        err::{StatAlignTimeError, StatItemError, StatJumpError, StatMaxWarpRangeError, StatWarpSpeedError},
    },
    util::RMap,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> ItemStats<'sol> {
    pub fn get_stat_speed(&mut self) -> Result<PValue, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_speed(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_align_time(
        &mut self,
        increasers: StatCtlAffectors,
    ) -> Result<StatAlignTime, StatItemError<StatAlignTimeError>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        let mut new_states = RMap::new();
        // The higher any of these attributes is, the longer it takes to align
        let attr_consts = sol.u_data.get_rd().get_attr_consts();
        for attr_rid in [attr_consts.agility, attr_consts.mass] {
            sol.internal_ctl_affectors_find(&mut new_states, item_uid, attr_rid, increasers, AffectionDir::Increase);
        }
        let savepoint = sol.internal_ctl_affectors_switch(new_states);
        let result = sol
            .svc
            .get_stat_item_align_time(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items));
        if let Some(savepoint) = savepoint {
            sol.internal_tx_rollback(savepoint);
        }
        result
    }
    pub fn get_stat_sig_radius(&mut self) -> Result<PValue, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_sig_radius(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_mass(&mut self, increasers: StatCtlAffectors) -> Result<PValue, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        let mut new_states = RMap::new();
        sol.internal_ctl_affectors_find(
            &mut new_states,
            item_uid,
            sol.u_data.get_rd().get_attr_consts().mass,
            increasers,
            AffectionDir::Increase,
        );
        let savepoint = sol.internal_ctl_affectors_switch(new_states);
        let result = sol
            .svc
            .get_stat_item_mass(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items));
        if let Some(savepoint) = savepoint {
            sol.internal_tx_rollback(savepoint);
        }
        result
    }
    pub fn get_stat_warp_speed(&mut self) -> Result<PValue, StatItemError<StatWarpSpeedError>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_warp_speed(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_max_warp_range(&mut self) -> Result<PValue, StatItemError<StatMaxWarpRangeError>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_max_warp_range(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_jump(
        &mut self,
        range: StatJumpRange,
        passenger_fit_ids: &[FitId],
        passenger_mass_increasers: StatCtlAffectors,
    ) -> Result<StatJump, StatItemError<StatJumpError>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        let passenger_fit_uids = passenger_fit_ids
            .iter()
            .filter_map(|fit_id| sol.u_data.fits.get_int_id_by_ext_id(fit_id))
            .collect_vec();
        let passenger_ship_uids = sol.u_data.get_fits_ship_uids(passenger_fit_uids.iter().copied());
        // Work on item states according to request
        let mut new_states = RMap::new();
        for &passenger_ship_uid in passenger_ship_uids.iter() {
            sol.internal_ctl_affectors_find(
                &mut new_states,
                passenger_ship_uid,
                sol.u_data.get_rd().get_attr_consts().mass,
                passenger_mass_increasers,
                AffectionDir::Increase,
            );
        }
        let savepoint = sol.internal_ctl_affectors_switch(new_states);
        // Collect stats
        let result = sol
            .svc
            .get_stat_item_jump(&sol.u_data, item_uid, range, &passenger_fit_uids)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items));
        // Revert item state changes
        if let Some(savepoint) = savepoint {
            sol.internal_tx_rollback(savepoint);
        }
        result
    }
}
