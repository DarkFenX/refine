use crate::{
    ModuleRack,
    ud::{UFitId, UFits, UItemVec},
};

pub(super) fn get_fit_rack_mut(u_fits: &mut UFits, fit_uid: UFitId, rack: ModuleRack) -> &mut UItemVec {
    let u_fit = u_fits.get_mut(fit_uid);
    match rack {
        ModuleRack::High => &mut u_fit.mods_high,
        ModuleRack::Mid => &mut u_fit.mods_mid,
        ModuleRack::Low => &mut u_fit.mods_low,
    }
}
