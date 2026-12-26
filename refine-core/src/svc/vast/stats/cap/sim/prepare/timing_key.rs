use crate::{
    Count, PValue,
    svc::{
        cycle::{CycleSeq, GetMainDuration},
        output::{Output, OutputComplex, OutputSimple},
        vast::aggr::{AggrHardDtSimple, AggrIterData, AggrPartData, AggrPartDataSpoolIter},
    },
};

pub(super) const TIME_ROUND_DIGITS: u32 = 10;

impl AggrIterData<PValue> {
    pub(super) fn extract_stagger_timing_key(&self) -> CycleSeq<CSeqPartTimingKey, CSeqHardDtTimingKey> {
        // Parts with equal timing are joined, even if their output amounts are different
        match self {
            Self::Regular(inner) => inner.get_cseq().convert_and_optimize(),
            Self::Spool(inner) => inner.get_cseq().convert_and_optimize(),
        }
    }
    pub(super) fn extract_merge_timing_key(&self) -> CycleSeq<CSeqPartTimingKey, CSeqHardDtTimingKey> {
        // Parts are never joined. Those with equal timing can have different output amounts, so it
        // matters how many times each of them is repeated
        match self {
            Self::Regular(inner) => inner.get_cseq().convert(),
            Self::Spool(inner) => inner.get_cseq().convert(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Cycle sequence
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct CSeqPartTimingKey {
    pub(super) duration: PValue,
    output: OutputTimingKey,
}
impl From<AggrPartData<PValue>> for CSeqPartTimingKey {
    fn from(part_data: AggrPartData<PValue>) -> Self {
        Self {
            duration: part_data.cycle_main_duration.sig_rounded(TIME_ROUND_DIGITS),
            output: OutputTimingKey::from_output(&part_data.output),
        }
    }
}
impl From<AggrPartDataSpoolIter<PValue>> for CSeqPartTimingKey {
    fn from(part_data: AggrPartDataSpoolIter<PValue>) -> Self {
        Self {
            duration: part_data.get_main_duration().sig_rounded(TIME_ROUND_DIGITS),
            // This one is based on base output and will yield the same output key
            output: OutputTimingKey::from_output(part_data.get_output_zero_spool()),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
pub(super) struct CSeqHardDtTimingKey {
    duration: PValue,
}
impl From<AggrHardDtSimple> for CSeqHardDtTimingKey {
    fn from(hard_dt: AggrHardDtSimple) -> Self {
        Self {
            duration: hard_dt.duration.sig_rounded(TIME_ROUND_DIGITS),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Output
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Copy, Clone, Eq, PartialEq, Hash)]
enum OutputTimingKey {
    Simple(OutputTimingKeySimple),
    Complex(OutputTimingKeyComplex),
}
impl OutputTimingKey {
    fn from_output(output: &Output<PValue>) -> Self {
        match output {
            Output::Simple(inner) => OutputTimingKey::Simple(OutputTimingKeySimple::from_output(inner)),
            Output::Complex(inner) => OutputTimingKey::Complex(OutputTimingKeyComplex::from_output(inner)),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct OutputTimingKeySimple {
    delay: PValue,
}
impl OutputTimingKeySimple {
    fn from_output(output: &OutputSimple<PValue>) -> Self {
        Self {
            delay: output.delay.sig_rounded(TIME_ROUND_DIGITS),
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash)]
struct OutputTimingKeyComplex {
    delay: PValue,
    repeats: Count,
    interval: PValue,
}
impl OutputTimingKeyComplex {
    fn from_output(output: &OutputComplex<PValue>) -> Self {
        Self {
            delay: output.delay.sig_rounded(TIME_ROUND_DIGITS),
            repeats: output.repeats,
            interval: output.interval.sig_rounded(TIME_ROUND_DIGITS),
        }
    }
}
