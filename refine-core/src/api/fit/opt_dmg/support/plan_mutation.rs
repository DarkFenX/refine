use crate::{ad::AItemId, ud::UAttrMutationRequest};

pub(in crate::api::fit::opt_dmg) struct OptDmgPlanMutation {
    // Position in the list of mutated candidates passed by the caller
    pub(in crate::api::fit::opt_dmg) input_index: usize,
    pub(in crate::api::fit::opt_dmg) mutator_aid: AItemId,
    pub(in crate::api::fit::opt_dmg) mutated_type_aid: AItemId,
    // Every attribute mutated by any candidate of the same mutated type, without a roll where this
    // candidate has none, so that switching between those candidates replaces all rolls
    pub(in crate::api::fit::opt_dmg) attrs: Vec<UAttrMutationRequest>,
}
