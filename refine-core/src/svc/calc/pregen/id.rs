use crate::{num::U32NonMax, util::DenseId};

#[derive(Copy, Clone, Eq, PartialEq)]
pub(in crate::svc::calc) struct NormalModTemplateId(U32NonMax);
impl NormalModTemplateId {
    pub(in crate::svc::calc) fn from_inner(inner: U32NonMax) -> Self {
        Self(inner)
    }
    pub(in crate::svc::calc) fn into_inner(self) -> U32NonMax {
        self.0
    }
}
impl DenseId for NormalModTemplateId {
    fn new(index: usize) -> Self {
        Self(U32NonMax::from_usize(index))
    }
    fn index(self) -> usize {
        self.0.into_usize()
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc::calc) struct SkillModTemplateId(U32NonMax);
impl DenseId for SkillModTemplateId {
    fn new(index: usize) -> Self {
        Self(U32NonMax::from_usize(index))
    }
    fn index(self) -> usize {
        self.0.into_usize()
    }
}
