//! Aggregators convert cycle sequence and output-per-cycle into a more processed form like
//! single-number stats.

pub(in crate::svc::vast) use accum::{SeqAccum, SeqInstanceAccum, SeqInstanceAccumMax};
pub(in crate::svc::vast) use local_burst::aggr_local_burst;
pub(in crate::svc::vast) use local_clip::aggr_local_clip;
pub(in crate::svc::vast) use local_iter::aggr_local_iter;
pub(in crate::svc::vast) use local_looped::aggr_local_looped;
pub(in crate::svc::vast) use local_time::aggr_local_time;
pub(in crate::svc::vast) use proj_burst::aggr_proj_burst;
pub(in crate::svc::vast) use proj_by_time_options::aggr_proj_by_time_options;
pub(in crate::svc::vast) use proj_clip::aggr_proj_clip;
pub(in crate::svc::vast) use proj_iter::aggr_proj_iter;
pub(in crate::svc::vast) use proj_looped::{aggr_proj_looped, aggr_proj_split};
pub(in crate::svc::vast) use proj_time::aggr_proj_time;
pub(in crate::svc::vast) use shared::{AggrHardDtSimple, AggrPartData};
pub(in crate::svc::vast) use shared_iter::{AggrIter, AggrIterData, AggrPartDataSpoolIter};

mod accum;
mod local_burst;
mod local_clip;
mod local_iter;
mod local_looped;
mod local_shared;
mod local_time;
mod proj_burst;
mod proj_by_time_options;
mod proj_clip;
mod proj_iter;
mod proj_looped;
mod proj_shared;
mod proj_time;
mod shared;
mod shared_clip;
mod shared_iter;
mod shared_looped;
mod shared_time;
mod traits;
