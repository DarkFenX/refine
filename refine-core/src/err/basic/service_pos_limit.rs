use crate::{FitId, OrderedPos};

#[derive(Clone, Debug, thiserror::Error)]
#[error("fit {fit_id} can't have services past position {}", OrderedPos::MAX)]
pub struct ServicePosLimitError {
    pub fit_id: FitId,
}
