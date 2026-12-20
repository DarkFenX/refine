use crate::{ModuleState, PValue, ad::AItemId};

pub(in crate::api::fit::opt_dmg) struct OptDmgPlanCandidate {
    pub(in crate::api::fit::opt_dmg) type_aid: AItemId,
    pub(in crate::api::fit::opt_dmg) state: ModuleState,
    pub(in crate::api::fit::opt_dmg) price: PValue,
}
