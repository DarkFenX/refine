use crate::{FitId, ModuleRack, OrderedPos};

#[derive(Clone, Debug, thiserror::Error)]
#[error("{rack} rack of fit {fit_id} can't have modules past position {}", OrderedPos::MAX)]
pub struct ModulePosLimitError {
    pub fit_id: FitId,
    pub rack: ModuleRack,
}
