/// Reverts everything commands of a batch changed since the latest open savepoint.
///
/// Responses of the reverted control commands are replaced with a "rolled back" variant.
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Copy, Clone)]
pub struct RollbackCmd;

////////////////////////////////////////////////////////////////////////////////////////////////////
// Construction
////////////////////////////////////////////////////////////////////////////////////////////////////
const impl Default for RollbackCmd {
    fn default() -> Self {
        Self
    }
}
impl RollbackCmd {
    pub const fn new() -> Self {
        Self
    }
}
