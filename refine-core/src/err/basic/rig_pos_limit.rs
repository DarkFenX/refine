use crate::{FitId, OrderedPos};

#[derive(Clone, Debug, thiserror::Error)]
#[error("fit {fit_id} can't have rigs past position {}", OrderedPos::MAX)]
pub struct RigPosLimitError {
    pub fit_id: FitId,
}
