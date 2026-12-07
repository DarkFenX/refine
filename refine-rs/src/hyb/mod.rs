pub use fit::FitHybridCmdBr;
pub(crate) use fit::{FitHybridCmd, FitHybridStep};
pub use sol::SolHybridCmdBr;
pub(crate) use sol::{SolHybridCmd, SolHybridStep};

mod fit;
mod sol;

pub mod err {
    pub use crate::{
        api::{FitHybridBatchError, SolHybridBatchError},
        hyb::{fit::FitHybridError, sol::SolHybridError},
    };
}
