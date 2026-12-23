use super::OptDmgPlanMutation;
use crate::{ModuleState, PValue, ad::AItemId};

pub(in crate::api::fit::opt_dmg) struct OptDmgPlanCandidate {
    // Base item type for mutated candidates
    pub(in crate::api::fit::opt_dmg) type_aid: AItemId,
    pub(in crate::api::fit::opt_dmg) state: ModuleState,
    pub(in crate::api::fit::opt_dmg) price: PValue,
    pub(in crate::api::fit::opt_dmg) mutation: Option<OptDmgPlanMutation>,
}
impl OptDmgPlanCandidate {
    /// Type of the item with mutation applied.
    pub(in crate::api::fit::opt_dmg) fn get_rendered_type_aid(&self) -> AItemId {
        match &self.mutation {
            Some(mutation) => mutation.mutated_type_aid,
            None => self.type_aid,
        }
    }
}
