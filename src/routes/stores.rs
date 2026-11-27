use std::collections::BTreeMap;

use axum::{Json, extract::State};

use crate::{AppState, cheapshark::types::Store, error::AppError};

/// List the stores CheapShark tracks, with absolute logo URLs.
#[utoipa::path(get, path = "/stores", tag = "stores", responses((status = 200, body = Vec<Store>)))]
pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Store>>, AppError> {
    Ok(Json(state.cheapshark.stores().await?))
}

/// Last update time (unix seconds) per store id; useful to know when to refetch deals.
#[utoipa::path(
    get, path = "/stores/last-change", tag = "stores",
    responses((status = 200, body = BTreeMap<String, i64>))
)]
pub async fn last_change(
    State(state): State<AppState>,
) -> Result<Json<BTreeMap<String, i64>>, AppError> {
    Ok(Json(state.cheapshark.stores_last_change().await?))
}
