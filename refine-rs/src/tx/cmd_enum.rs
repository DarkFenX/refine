use crate::tx::{RollbackCmd, SavepointCmd};

#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize),
    serde(tag = "type", rename_all = "snake_case")
)]
#[derive(Copy, Clone)]
pub enum TxEnumCmd {
    Savepoint(SavepointCmd),
    Rollback(RollbackCmd),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
// Not public because there is no direct consumer of the command; this command is usable only via
// hybrid batching endpoint
impl SavepointCmd {
    pub(crate) const fn into_tx(self) -> TxEnumCmd {
        TxEnumCmd::Savepoint(self)
    }
}
impl RollbackCmd {
    pub(crate) const fn into_tx(self) -> TxEnumCmd {
        TxEnumCmd::Rollback(self)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Error
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(thiserror::Error, Debug)]
pub enum TxEnumError {
    #[error("there is no savepoint to roll back to")]
    NoSavepoint,
    #[error("more than {} savepoints are open", SavepointCmd::NESTING_LIMIT)]
    SavepointLimit,
    #[error("savepoint is not rolled back")]
    NoRollback,
}
