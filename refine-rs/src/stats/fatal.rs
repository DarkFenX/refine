use crate::stats::err::core::{StatFitShipAppliedError, StatItemAppliedError};

pub(in crate::stats) trait StatErrorFatality {
    fn is_fatal(&self) -> bool;
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Fit errors
////////////////////////////////////////////////////////////////////////////////////////////////////
impl StatErrorFatality for StatFitShipAppliedError<!> {
    fn is_fatal(&self) -> bool {
        match self {
            Self::NoShip(..) => true,
            Self::ItemNotLoaded(..) => true,
            Self::UnsupportedStat(..) => true,
            Self::StatSpecific(..) => false,
            Self::ProjecteeNotFound(..) => false,
            Self::ProjecteeCantTakeProjs(..) => false,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Item errors
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<SS> StatErrorFatality for StatItemAppliedError<SS>
where
    SS: std::error::Error,
{
    fn is_fatal(&self) -> bool {
        match self {
            Self::ItemNotLoaded(..) => true,
            Self::UnsupportedStat(..) => true,
            Self::StatSpecific(..) => false,
            Self::ProjecteeNotFound(..) => false,
            Self::ProjecteeCantTakeProjs(..) => false,
        }
    }
}
