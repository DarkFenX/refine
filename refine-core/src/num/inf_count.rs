use crate::Count;

/// Count which can be infinite.
///
/// Serialization notes: an infinite count is serialized as "inf".
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub enum InfCount {
    Count(Count),
    Infinite,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
mod custom_serde {
    use serde::{Serialize, Serializer};

    use super::*;

    impl Serialize for InfCount {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            match self {
                Self::Count(count) => count.serialize(serializer),
                Self::Infinite => serializer.serialize_str("inf"),
            }
        }
    }
}
