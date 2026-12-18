use crate::{sol::SolCore, ud::UUnifiedItemKey};

pub(in crate::api) trait ItemSealed: Sized {
    fn get_ukey(&self) -> UUnifiedItemKey;
    fn get_sol(&self) -> &SolCore;
    fn get_sol_mut(&mut self) -> &mut SolCore;
}
