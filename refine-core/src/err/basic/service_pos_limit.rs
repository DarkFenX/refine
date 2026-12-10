use crate::{FitId, RackPos};

#[derive(Clone, Debug, thiserror::Error)]
#[error("fit {fit_id} can't have services past position {}", RackPos::MAX)]
pub struct ServicePosLimitError {
    pub fit_id: FitId,
}
