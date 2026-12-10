use crate::{FitId, RackPos};

#[derive(Clone, Debug, thiserror::Error)]
#[error("fit {fit_id} can't have rigs past position {}", RackPos::MAX)]
pub struct RigPosLimitError {
    pub fit_id: FitId,
}
