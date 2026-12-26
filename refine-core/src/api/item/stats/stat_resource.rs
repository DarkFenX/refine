use crate::{
    PValue, Value,
    stats::{ItemStats, StatRounding, err::StatItemError},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> ItemStats<'sol> {
    pub fn get_stat_cpu_use(&mut self, rounding: StatRounding) -> Result<Value, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_cpu_use(&sol.u_data, item_uid, rounding)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_powergrid_use(&mut self, rounding: StatRounding) -> Result<Value, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_powergrid_use(&sol.u_data, item_uid, rounding)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_calibration_use(&mut self) -> Result<Value, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_calibration_use(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_drone_bay_use(&mut self) -> Result<PValue, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_drone_bay_use(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_drone_bandwidth_use(&mut self) -> Result<Value, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_drone_bandwidth_use(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
    pub fn get_stat_fighter_bay_use(&mut self) -> Result<PValue, StatItemError<!>> {
        let item_uid = self.get_uid()?;
        let sol = &mut *self.sol;
        sol.svc
            .get_stat_item_fighter_bay_use(&sol.u_data, item_uid)
            .map_err(|e| StatItemError::from_svc_err(e, &sol.u_data.items))
    }
}
