use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use axum_extra::extract::WithRejection;
use serde::Deserialize;

use super::shared::SrcParams;
use crate::{err::ApiError, state::AppState};

#[derive(Deserialize)]
pub(crate) struct AddSrcReqBody {
    data_version: String,
    data_format: String,
    data_base_url: String,
    make_default: Option<bool>,
}

pub(crate) async fn add_src(
    State(state): State<AppState>,
    Path(src_alias): Path<String>,
    WithRejection(Query(params), _): WithRejection<Query<SrcParams>, ApiError>,
    WithRejection(Json(payload), _): WithRejection<Json<AddSrcReqBody>, ApiError>,
) -> impl IntoResponse {
    match internal_add_src(state, src_alias, params, payload).await {
        Ok(src_info) => (StatusCode::CREATED, Json(src_info)).into_response(),
        Err(err) => err.into_response(),
    }
}

async fn internal_add_src(
    state: AppState,
    src_alias: String,
    params: SrcParams,
    payload: AddSrcReqBody,
) -> Result<rs::src::SrcInfo, ApiError> {
    let src_alias = rs::SrcAlias::try_pruned(&src_alias).map_err(|err| ApiError::PathSrcParseOnAdd(src_alias, err))?;
    let make_default = payload.make_default.unwrap_or(false);
    // A handler might need to create HTTP client, which is a blocking operation
    let ed_handler = match tokio::task::spawn_blocking(move || {
        make_ed_handler(payload.data_format, payload.data_base_url, payload.data_version)
    })
    .await
    {
        Ok(result) => result?,
        Err(join_err) => std::panic::resume_unwind(join_err.into_panic()),
    };
    let ad_cacher = state
        .get_cache_dir()
        .map(|cache_dir| radc::PostcardZfsAdc::new(cache_dir, src_alias).into());
    let (_, src_info) = state
        .get_refine()
        .add_src_and_get_info(src_alias, make_default, ed_handler, ad_cacher, params.into_info_mode())
        .await?;
    Ok(src_info)
}

fn make_ed_handler(
    data_format: String,
    base_url: String,
    data_version: String,
) -> Result<rs::src::EveDataHandler, ApiError> {
    match data_format.to_lowercase().as_str() {
        "phb" | "phobos" => match redh::PhbHttpEdh::try_new(base_url, data_version) {
            Ok(ed_handler) => Ok(ed_handler.into()),
            Err(err) => Err(ApiError::EdhInit(Box::new(err))),
        },
        "sde" => match redh::SdeHttpEdh::try_new(base_url, data_version) {
            Ok(ed_handler) => Ok(ed_handler.into()),
            Err(err) => Err(ApiError::EdhInit(Box::new(err))),
        },
        _ => Err(ApiError::EdhNotFound(data_format)),
    }
}
