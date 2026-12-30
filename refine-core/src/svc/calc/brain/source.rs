use crate::{ad::AItemId, ud::UItemId};

#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::calc) enum BrainSource {
    Implant(UItemId),
    Skill(AItemId),
}
