use crate::{CmdResp, FitId, FitIdBr, FleetId, FleetIdBr, ItemId, ItemIdBr, err::BrResolveError};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(transparent))]
#[derive(Clone)]
pub struct CmdResps {
    data: Vec<CmdResp>,
}
impl CmdResps {
    pub fn get(&self, index: usize) -> Option<&CmdResp> {
        self.data.get(index)
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &CmdResp> {
        self.data.iter()
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
    pub fn resolve_fleet_id(&self, fleet_id: FleetIdBr) -> Result<FleetId, BrResolveError> {
        match fleet_id {
            FleetIdBr::Id(item_id) => Ok(item_id),
            FleetIdBr::Br(index) => self.get_fleet_id(index),
        }
    }
    pub fn resolve_fit_id(&self, fit_id: FitIdBr) -> Result<FitId, BrResolveError> {
        match fit_id {
            FitIdBr::Id(item_id) => Ok(item_id),
            FitIdBr::Br(index) => self.get_fit_id(index),
        }
    }
    pub fn resolve_item_id(&self, item_id: ItemIdBr) -> Result<ItemId, BrResolveError> {
        match item_id {
            ItemIdBr::Id(item_id) => Ok(item_id),
            ItemIdBr::BrMain(index) => self.get_item_id(index),
            ItemIdBr::BrCharge(index) => self.get_charge_item_id(index),
        }
    }
}
impl IntoIterator for CmdResps {
    type Item = CmdResp;
    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        self.data.into_iter()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl CmdResps {
    pub(crate) fn new() -> Self {
        Self { data: Vec::new() }
    }
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
        }
    }
    pub(crate) fn with_resp(resp: CmdResp) -> Self {
        Self { data: vec![resp] }
    }
    pub(crate) fn append(&mut self, resp: CmdResp) {
        self.data.push(resp);
    }
    pub(crate) fn set_rolled_back(&mut self, index: usize) {
        self.data[index] = CmdResp::RolledBack;
    }
    pub(crate) fn resolve_fit_ids(&self, br_fit_ids: Vec<FitIdBr>) -> Result<Vec<FitId>, BrResolveError> {
        let mut fit_ids = Vec::with_capacity(br_fit_ids.len());
        for backref_fit_id in br_fit_ids.into_iter() {
            fit_ids.push(self.resolve_fit_id(backref_fit_id)?);
        }
        Ok(fit_ids)
    }
    pub(crate) fn resolve_fit_ids_lossy(&self, br_fit_ids: Vec<FitIdBr>) -> Vec<FitId> {
        let mut fit_ids = Vec::with_capacity(br_fit_ids.len());
        fit_ids.extend(
            br_fit_ids
                .into_iter()
                .filter_map(|br_fit_id| self.resolve_fit_id(br_fit_id).ok()),
        );
        fit_ids
    }
    pub(crate) fn resolve_item_ids(&self, br_item_ids: Vec<ItemIdBr>) -> Result<Vec<ItemId>, BrResolveError> {
        let mut item_ids = Vec::with_capacity(br_item_ids.len());
        for br_item_id in br_item_ids.into_iter() {
            item_ids.push(self.resolve_item_id(br_item_id)?);
        }
        Ok(item_ids)
    }
    pub(crate) fn resolve_item_ids_lossy(&self, br_item_ids: Vec<ItemIdBr>) -> Vec<ItemId> {
        let mut item_ids = Vec::with_capacity(br_item_ids.len());
        item_ids.extend(
            br_item_ids
                .into_iter()
                .filter_map(|br_item_id| self.resolve_item_id(br_item_id).ok()),
        );
        item_ids
    }
    pub(crate) fn resolve_item_id_opt(&self, item_id: Option<ItemIdBr>) -> Result<Option<ItemId>, BrResolveError> {
        Ok(match item_id {
            Some(item_id) => Some(self.resolve_item_id(item_id)?),
            None => None,
        })
    }
    // Private methods
    fn get_fleet_id(&self, index: usize) -> Result<FleetId, BrResolveError> {
        self.get_resp(index)?
            .get_fleet_id()
            .ok_or(BrResolveError::NoFleetId(index))
    }
    fn get_fit_id(&self, index: usize) -> Result<FitId, BrResolveError> {
        self.get_resp(index)?.get_fit_id().ok_or(BrResolveError::NoFitId(index))
    }
    fn get_item_id(&self, index: usize) -> Result<ItemId, BrResolveError> {
        self.get_resp(index)?
            .get_item_id()
            .ok_or(BrResolveError::NoItemId(index))
    }
    fn get_charge_item_id(&self, index: usize) -> Result<ItemId, BrResolveError> {
        self.get_resp(index)?
            .get_charge_item_id()
            .ok_or(BrResolveError::NoChargeItemId(index))
    }
    fn get_resp(&self, index: usize) -> Result<&CmdResp, BrResolveError> {
        match self.data.get(index) {
            Some(CmdResp::RolledBack) => Err(BrResolveError::RolledBack(index)),
            Some(resp) => Ok(resp),
            None => Err(BrResolveError::NotFound(index)),
        }
    }
}
