use crate::{
    rd::REffectId,
    svc::cycle::{CseqFull, CycleFailureReason},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Access interface
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Cycle sequences of an item's effects.
pub(in crate::svc) struct CseqMap {
    // Items have few cycling effects (1-5), so entries are kept in a vector and searched linearly.
    cseqs: Vec<(REffectId, CseqFull)>,
    // Normally empty
    failures: Vec<(REffectId, CycleFailureReason)>,
}
impl CseqMap {
    // Cycle sequences
    pub(in crate::svc) fn cseq_get(&self, effect_rid: REffectId) -> Option<&CseqFull> {
        self.cseqs
            .iter()
            .find(|(entry_effect_rid, _)| *entry_effect_rid == effect_rid)
            .map(|(_, cseq)| cseq)
    }
    pub(in crate::svc::cycle) fn cseq_slice(&self) -> &[(REffectId, CseqFull)] {
        &self.cseqs
    }
    // Failures
    pub(in crate::svc) fn failure_iter(&self) -> impl ExactSizeIterator<Item = (REffectId, CycleFailureReason)> {
        self.failures.iter().copied()
    }
    pub(in crate::svc::cycle::item_getters) fn failure_get(&self, effect_rid: REffectId) -> Option<CycleFailureReason> {
        self.failures
            .iter()
            .find(|(failure_effect_rid, _)| *failure_effect_rid == effect_rid)
            .map(|(_, reason)| *reason)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Builder interface
////////////////////////////////////////////////////////////////////////////////////////////////////
impl CseqMap {
    pub(super) fn new() -> Self {
        Self {
            cseqs: Vec::new(),
            failures: Vec::new(),
        }
    }
    pub(super) fn clear(&mut self) {
        self.cseqs.clear();
        self.failures.clear();
    }
    // Cycle sequences
    pub(super) fn cseq_reserve(&mut self, additional: usize) {
        self.cseqs.reserve(additional)
    }
    pub(super) fn cseq_insert(&mut self, effect_rid: REffectId, cseq: CseqFull) {
        // Builders should insert every effect max once
        self.cseqs.push((effect_rid, cseq))
    }
    pub(super) fn cseq_retain(&mut self, mut func: impl FnMut(REffectId, &mut CseqFull) -> bool) {
        self.cseqs.retain_mut(|(effect_rid, cseq)| func(*effect_rid, cseq))
    }
    // Failures
    pub(super) fn failure_insert(&mut self, effect_rid: REffectId, reason: CycleFailureReason) {
        self.failures.push((effect_rid, reason))
    }
}
