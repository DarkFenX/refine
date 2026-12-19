pub use mutation::{
    AttrMutateRawError, DormantMutation, EffectiveMutation, FullMAttr, FullMAttrGetError, FullMAttrIter,
    FullMAttrValueSetError, Mutation, MutationAddError, RawMAttr, RawMAttrGetError, RawMAttrIter,
};
pub(in crate::api) use ordered::{
    add_to_ordered, get_ordered_add_pos, get_ordered_add_undo_mode, move_within_ordered, remove_from_ordered,
    return_to_ordered,
};
pub use proj::{Proj, ProjAddError, ProjGetError, ProjIter, RangedProj, RangedProjIter};
pub(in crate::api) use ship_rib::get_ship_rib;

mod active_stat;
mod mutation;
mod ordered;
mod proj;
mod ship_rib;
