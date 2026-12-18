use crate::{rd::REffect, svc::cycle::CseqFull};

pub(in crate::svc) struct SelectedCseq<'u, 'm, T> {
    pub(in crate::svc) effect: &'u REffect,
    pub(in crate::svc) cseq: &'m CseqFull,
    pub(in crate::svc) selected: T,
}
