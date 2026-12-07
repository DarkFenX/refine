use crate::sol::SolCore;

pub(crate) trait TxTarget {
    fn get_sol_core_mut(&mut self) -> &mut SolCore;
}
