use super::{seq_var_loop_lim_sin::CSeqLoopLimSin, seq_var_loop_sin::CSeqLoopSin};

/// Sequence which has hard downtime.
#[derive(Copy, Clone)]
pub(in crate::svc) enum CycleSeqHardDt<'a, D, HDT> {
    LoopSin(&'a CSeqLoopSin<D, HDT>),
    LoopLimSin(&'a CSeqLoopLimSin<D, HDT>),
}
