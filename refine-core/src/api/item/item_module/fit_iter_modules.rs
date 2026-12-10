use crate::{EntityIter, Fit, Module, ModuleRack};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Fit<'sol> {
    /// Iterates over modules of a rack, ordered by position.
    pub fn iter_modules(&mut self, rack: ModuleRack) -> EntityIter<'_, Module<'_>> {
        let u_fit = self.sol.u_data.fits.get(self.uid);
        let u_module_vec = match rack {
            ModuleRack::High => &u_fit.mods_high,
            ModuleRack::Mid => &u_fit.mods_mid,
            ModuleRack::Low => &u_fit.mods_low,
        };
        let module_uids = u_module_vec.iter_uids().collect();
        EntityIter::new(self.sol, module_uids)
    }
}
