use crate::{
    err::basic::{AttrFoundError, ItemFoundError, ItemLoadedError, ItemReceiveProjError, SupportedStatError},
    svc::err::IntStatItemError,
    ud::{ProjecteeUidError, UItems},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public - general
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Debug, thiserror::Error)]
pub enum ItemAttrGetError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
    #[error(transparent)]
    AttrNotFound(#[from] AttrFoundError),
}

#[derive(Debug, thiserror::Error)]
pub enum ItemAttrsIterError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
}

#[derive(Debug, thiserror::Error)]
pub enum ItemEffectsIterError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
}

#[derive(Debug, thiserror::Error)]
pub enum ItemAttrModifiersIterError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
    #[error(transparent)]
    AttrNotFound(#[from] AttrFoundError),
}

#[derive(Debug, thiserror::Error)]
pub enum ItemAllModifiersIterError {
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public - stats errors
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone, Debug, thiserror::Error)]
pub enum StatItemError<SS>
where
    SS: std::error::Error,
{
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
    #[error(transparent)]
    UnsupportedStat(#[from] SupportedStatError),
    #[error(transparent)]
    StatSpecific(SS),
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum StatItemAppliedError<SS>
where
    SS: std::error::Error,
{
    #[error(transparent)]
    ItemNotLoaded(#[from] ItemLoadedError),
    #[error(transparent)]
    UnsupportedStat(#[from] SupportedStatError),
    #[error(transparent)]
    StatSpecific(SS),
    #[error(transparent)]
    ProjecteeNotFound(#[from] ItemFoundError),
    #[error(transparent)]
    ProjecteeCantTakeProjs(#[from] ItemReceiveProjError),
}
// Conversions
impl<SS> From<ProjecteeUidError> for StatItemAppliedError<SS>
where
    SS: std::error::Error,
{
    fn from(uid_err: ProjecteeUidError) -> Self {
        match uid_err {
            ProjecteeUidError::ProjecteeNotFound(uid_err) => uid_err.into(),
            ProjecteeUidError::ProjecteeCantTakeProjs(uid_err) => uid_err.into(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
// Conversions
impl<SS> StatItemError<SS>
where
    SS: std::error::Error,
{
    pub(crate) fn from_svc_err(svc_err: IntStatItemError<SS>, u_items: &UItems) -> Self {
        match svc_err {
            IntStatItemError::ItemNotLoaded(svc_err) => ItemLoadedError::from_svc_err(svc_err, u_items).into(),
            IntStatItemError::UnsupportedStat(svc_err) => SupportedStatError::from_svc_err(svc_err, u_items).into(),
            IntStatItemError::StatSpecific(stat_err) => Self::StatSpecific(stat_err),
        }
    }
}
// Conversions
impl<SS> StatItemAppliedError<SS>
where
    SS: std::error::Error,
{
    pub(in crate::api::item) fn from_svc_err(svc_err: IntStatItemError<SS>, u_items: &UItems) -> Self {
        match svc_err {
            IntStatItemError::ItemNotLoaded(svc_err) => ItemLoadedError::from_svc_err(svc_err, u_items).into(),
            IntStatItemError::UnsupportedStat(svc_err) => SupportedStatError::from_svc_err(svc_err, u_items).into(),
            IntStatItemError::StatSpecific(stat_err) => Self::StatSpecific(stat_err),
        }
    }
}
