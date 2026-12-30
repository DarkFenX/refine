//! Finds rigs and low slot modules for the free slots of a fit, which give the most damage within a
//! budget and can be fitted together.
//!
//! Trying every combination takes too long, so there are two layers. Items which do more than just
//! add damage are fixed: every set of those is tried. For each set, a search finds the best modules
//! for the remaining slots, skipping most of their combinations.
//!
//! # Steps
//!
//! 1. Measure what candidates do, by fitting them alone and together. All that is known in advance
//!    is that rigs take rig slots and calibration, and modules take low slots, CPU and powergrid.
//! 2. Give every type a role:
//!    - fixed: changes something besides damage, or works together with other candidates
//!      (synchronizers). Rigs which add damage are fixed too, since they have their own slots and
//!      calibration, and share stacking penalties with modules;
//!    - fitting: only leaves more CPU or powergrid (co-processors);
//!    - free: only adds damage, and always does it in the same way (gyrostabilizers);
//!    - idle: is of no use without fixed items.
//! 3. List all sets of fixed items which can be fitted and bought.
//! 4. For each set, find the best free modules as if there was enough of CPU and powergrid. If they
//!    can be fitted, no fitting item can make the set better.
//! 5. Otherwise, search again with what there is, and with every reasonable way to add fitting
//!    items.
//!
//! The search describes damage with a formula, which is measured for each set. If the formula does
//! not work for some of modules, they become fixed for this set, and all ways to add them make more
//! sets.
//!
//! All sets share the best known result, so most of searches end early. The formula only tells what
//! can be skipped: whatever can be the best is fitted, validated and calculated in the regular way.
//!
//! # Code
//!
//! - `measure`: steps 1 and 2;
//! - `run`: steps 4 and 5, on any count of solar systems at once;
//! - `search`: finds the best free modules for one set;
//! - `support`: candidates, their sets (step 3), fitting, hard limits, validation and the stat.

pub use candidate_mutated::OptDmgCandidateMutated;
pub use candidate_unlimited::OptDmgCandidateUnlimited;
pub use error::OptDmgError;
pub use plan::OptDmgPlan;
pub use result::OptDmgResult;
pub use run::OptDmgSearch;
pub use stat_options::OptDmgStatOptions;

mod candidate_mutated;
mod candidate_unlimited;
mod error;
mod fit_opt_dmg;
mod fit_plan_opt_dmg;
mod fit_run_opt_dmg;
mod measure;
mod plan;
mod result;
mod run;
mod search;
mod stat_options;
mod support;
