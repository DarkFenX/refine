use super::{
    seq_hard_dt::CycleSeqHardDt, seq_split::CycleSeqSplit, seq_var_lim::CSeqLim, seq_var_lim_inf::CSeqLimInf,
    seq_var_lim_sin_inf::CSeqLimSinInf, seq_var_loop_lim_sin::CSeqLoopLimSin, seq_var_loop_sin::CSeqLoopSin,
};
use crate::{
    svc::cycle::{CSeqHardDtFull, CycleDataFull},
    util::LibConverter,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Full data
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(in crate::svc) type CseqFull = CycleSeq<CycleDataFull, CSeqHardDtFull>;
impl CseqFull {
    /// If there are cycles after item ran out of charges.
    pub(in crate::svc) fn is_running_out_of_charges(&self) -> bool {
        match self {
            Self::Lim(inner) => inner.is_running_out_of_charges(),
            Self::LimInf(inner) => inner.is_running_out_of_charges(),
            Self::LimSinInf(inner) => inner.is_running_out_of_charges(),
            Self::LoopSin(inner) => inner.is_running_out_of_charges(),
            Self::LoopLimSin(inner) => inner.is_running_out_of_charges(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Generic
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(in crate::svc) enum CycleSeq<D, HDT> {
    Lim(CSeqLim<D>),
    LimInf(CSeqLimInf<D>),
    LimSinInf(CSeqLimSinInf<D>),
    LoopSin(CSeqLoopSin<D, HDT>),
    LoopLimSin(CSeqLoopLimSin<D, HDT>),
}
impl<D, HDT> CycleSeq<D, HDT>
where
    D: Copy,
{
    pub(in crate::svc) fn get_first_cycle(&self) -> &D {
        match self {
            Self::Lim(inner) => inner.get_first_cycle(),
            Self::LimInf(inner) => inner.get_first_cycle(),
            Self::LimSinInf(inner) => inner.get_first_cycle(),
            Self::LoopSin(inner) => inner.get_first_cycle(),
            Self::LoopLimSin(inner) => inner.get_first_cycle(),
        }
    }
    pub(in crate::svc) fn get_hard_dt(&self) -> Option<&HDT> {
        match self {
            Self::Lim(..) => None,
            Self::LimInf(..) => None,
            Self::LimSinInf(..) => None,
            Self::LoopSin(inner) => inner.get_hard_dt(),
            Self::LoopLimSin(inner) => inner.get_hard_dt(),
        }
    }
    pub(in crate::svc) fn get_hard_dt_seq(&self) -> Option<CycleSeqHardDt<'_, D, HDT>> {
        match self {
            Self::Lim(..) | Self::LimInf(..) | Self::LimSinInf(..) => None,
            Self::LoopSin(inner) => inner.get_hard_dt().map(|_| CycleSeqHardDt::LoopSin(inner)),
            Self::LoopLimSin(inner) => inner.get_hard_dt().map(|_| CycleSeqHardDt::LoopLimSin(inner)),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<D, HDT> CycleSeq<D, HDT> {
    pub(in crate::svc) fn split_lim_loop(self) -> CycleSeqSplit<D, HDT>
    where
        D: Copy,
        HDT: Copy,
    {
        match self {
            Self::Lim(inner) => inner.split_lim_loop(),
            Self::LimInf(inner) => inner.split_lim_loop(),
            Self::LimSinInf(inner) => inner.split_lim_loop(),
            Self::LoopSin(inner) => inner.split_lim_loop(),
            Self::LoopLimSin(inner) => inner.split_lim_loop(),
        }
    }
    pub(in crate::svc) fn convert<D2, HDT2>(self) -> CycleSeq<D2, HDT2>
    where
        D2: From<D>,
        HDT2: From<HDT>,
    {
        match self {
            Self::Lim(inner) => CycleSeq::Lim(inner.convert()),
            Self::LimInf(inner) => CycleSeq::LimInf(inner.convert()),
            Self::LimSinInf(inner) => CycleSeq::LimSinInf(inner.convert()),
            Self::LoopSin(inner) => CycleSeq::LoopSin(inner.convert()),
            Self::LoopLimSin(inner) => CycleSeq::LoopLimSin(inner.convert()),
        }
    }
    pub(in crate::svc) fn convert_and_optimize<D2, HDT2>(self) -> CycleSeq<D2, HDT2>
    where
        D2: From<D> + Eq,
        HDT2: From<HDT>,
    {
        match self {
            Self::Lim(inner) => inner.convert().optimize(),
            Self::LimInf(inner) => inner.convert().optimize(),
            Self::LimSinInf(inner) => inner.convert().optimize(),
            Self::LoopSin(inner) => inner.convert().optimize(),
            Self::LoopLimSin(inner) => inner.convert().optimize(),
        }
    }
    pub(in crate::svc) fn convert_with_and_optimize<C, D2, HDT2>(self, converter: &mut C) -> CycleSeq<D2, HDT2>
    where
        C: LibConverter<D, D2>,
        D2: Eq,
        HDT2: From<HDT>,
    {
        match self {
            Self::Lim(inner) => inner.convert_with(converter).optimize(),
            Self::LimInf(inner) => inner.convert_with(converter).optimize(),
            Self::LimSinInf(inner) => inner.convert_with(converter).optimize(),
            Self::LoopSin(inner) => inner.convert_with(converter).optimize(),
            Self::LoopLimSin(inner) => inner.convert_with(converter).optimize(),
        }
    }
}
