use std::str::FromStr;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use axum_extra::extract::WithRejection;

use crate::{err::ApiError, state::AppState};

pub(crate) async fn opt_fit_dmg(
    State(state): State<AppState>,
    Path((sol_id, fit_id)): Path<(String, String)>,
    WithRejection(Json(payload), _): WithRejection<Json<rs::opt::FitOptDmgCmd>, ApiError>,
) -> impl IntoResponse {
    match internal_opt_fit_dmg(state, sol_id, fit_id, payload).await {
        Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
        Err(err) => err.into_response(),
    }
}

async fn internal_opt_fit_dmg(
    state: AppState,
    sol_id: String,
    fit_id: String,
    payload: rs::opt::FitOptDmgCmd,
) -> Result<rs::opt::FitOptDmgResp, ApiError> {
    let sol_id = rs::SolId::from_str(&sol_id)?;
    let fit_id = rs::FitId::from_str(&fit_id)?;
    let resp = state
        .get_refine()
        .get_sol(sol_id)
        .await?
        .get_fit(fit_id)
        .await?
        .opt_dmg(payload)
        .await?;
    Ok(resp)
}
