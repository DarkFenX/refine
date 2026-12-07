pub use id::{SolId, SolIdParseError};
pub use refine_add_sol::SolAddError;
pub use refine_get_sol::SolGetError;
pub use sol::Sol;
pub use sol_batch_fitting_app::{
    AppStatsCmd, SolFittingAppEnforcedError, SolFittingAppEnforcedResp, SolFittingAppSimpleError,
    SolFittingAppSimpleResp, StatsCmdBuilderInput, ValCheckerInput, ValCheckerResult, ValCheckerSol, ValEnforcer,
};
pub use sol_batch_hybrid::SolHybridBatchError;
pub use sol_remove::SolRemoveError;
pub use sol_switch_src::SolSwitchSrcError;

mod id;
mod refine_add_sol;
mod refine_get_sol;
mod sol;
mod sol_batch_fitting_app;
mod sol_batch_hybrid;
mod sol_change;
mod sol_get_info;
mod sol_get_stats;
mod sol_remove;
mod sol_switch_src;
mod sol_validate;
