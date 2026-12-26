use crate::UnitInterval;

/// Describes how charged a cycle is.
#[derive(Copy, Clone)]
pub(in crate::svc) enum Chargedness {
    /// Effect does not use charges, or there is no loaded charge
    NotUsed,
    Charged(UnitInterval),
    /// There is a loaded charge, but not enough of it for this cycle
    RanOut,
}
impl Chargedness {
    pub(in crate::svc) const FULL: Self = Self::Charged(UnitInterval::ONE);

    pub(in crate::svc) fn is_ran_out(self) -> bool {
        matches!(self, Self::RanOut)
    }
}
