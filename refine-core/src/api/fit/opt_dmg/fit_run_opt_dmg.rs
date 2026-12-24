use super::run::{OptDmgSearch, Worker};
use crate::{Fit, sol::SolCore, ud::UFitId};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Takes part in the search until there is nothing left to do.
    ///
    /// The fit should be the one the plan was made for, or its copy in a clone of the solar system.
    pub fn run_opt_dmg(&mut self, search: &OptDmgSearch) {
        self.sol.internal_run_opt_dmg(self.uid, search);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl SolCore {
    fn internal_run_opt_dmg(&mut self, fit_uid: UFitId, search: &OptDmgSearch) {
        self.internal_with_unrecorded_changes(|sol| Worker::run(sol, fit_uid, search));
    }
}
